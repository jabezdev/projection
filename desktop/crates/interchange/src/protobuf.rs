pub enum Value<'a> {
    Varint(u64),
    Bytes(&'a [u8]),
    Fixed,
}

fn varint(buf: &[u8], at: &mut usize) -> anyhow::Result<u64> {
    let mut result = 0u64;
    for shift in (0..70).step_by(7) {
        let byte = *buf.get(*at).ok_or_else(|| anyhow::anyhow!("the file ends in the middle of a value"))?;
        *at += 1;
        result |= u64::from(byte & 0x7F) << shift.min(63);
        if byte & 0x80 == 0 {
            return Ok(result);
        }
    }
    anyhow::bail!("a number in the file is too long")
}

pub fn fields(buf: &[u8]) -> anyhow::Result<Vec<(u32, Value<'_>)>> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < buf.len() {
        let key = varint(buf, &mut at)?;
        let number = (key >> 3) as u32;
        let value = match key & 7 {
            0 => Value::Varint(varint(buf, &mut at)?),
            1 => {
                let end = at.checked_add(8).filter(|e| *e <= buf.len()).ok_or_else(|| anyhow::anyhow!("the file ends in the middle of a value"))?;
                at = end;
                Value::Fixed
            }
            2 => {
                let len = varint(buf, &mut at)? as usize;
                let end = at.checked_add(len).filter(|e| *e <= buf.len()).ok_or_else(|| anyhow::anyhow!("the file ends in the middle of a value"))?;
                let bytes = &buf[at..end];
                at = end;
                Value::Bytes(bytes)
            }
            5 => {
                let end = at.checked_add(4).filter(|e| *e <= buf.len()).ok_or_else(|| anyhow::anyhow!("the file ends in the middle of a value"))?;
                at = end;
                Value::Fixed
            }
            other => anyhow::bail!("unknown field type {other}"),
        };
        out.push((number, value));
    }
    Ok(out)
}

pub fn all<'a>(buf: &'a [u8], number: u32) -> Vec<&'a [u8]> {
    fields(buf).unwrap_or_default().into_iter().filter(|(n, _)| *n == number).filter_map(|(_, v)| if let Value::Bytes(b) = v { Some(b) } else { None }).collect()
}

pub fn first<'a>(buf: &'a [u8], number: u32) -> Option<&'a [u8]> {
    all(buf, number).into_iter().next()
}

pub fn string(buf: &[u8], number: u32) -> Option<String> {
    first(buf, number).map(|b| String::from_utf8_lossy(b).into_owned()).filter(|s| !s.is_empty())
}

pub fn number(buf: &[u8], field: u32) -> Option<u64> {
    fields(buf).ok()?.into_iter().find_map(|(n, v)| if let (true, Value::Varint(x)) = (n == field, v) { Some(x) } else { None })
}

#[cfg(test)]
pub fn put(out: &mut Vec<u8>, field: u32, body: &[u8]) {
    let mut key = u64::from(field) << 3 | 2;
    loop {
        let byte = (key & 0x7F) as u8;
        key >>= 7;
        out.push(if key == 0 { byte } else { byte | 0x80 });
        if key == 0 { break; }
    }
    let mut len = body.len();
    loop {
        let byte = (len & 0x7F) as u8;
        len >>= 7;
        out.push(if len == 0 { byte } else { byte | 0x80 });
        if len == 0 { break; }
    }
    out.extend_from_slice(body);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_messages_are_walked_by_field_number() {
        let mut inner = Vec::new();
        put(&mut inner, 1, b"hello");
        let mut outer = Vec::new();
        put(&mut outer, 3, b"name");
        put(&mut outer, 7, &inner);
        outer.extend_from_slice(&[0x08, 0x96, 0x01]);
        assert_eq!(string(&outer, 3).as_deref(), Some("name"));
        assert_eq!(string(first(&outer, 7).unwrap(), 1).as_deref(), Some("hello"));
        assert_eq!(number(&outer, 1), Some(150));
    }

    #[test]
    fn truncated_input_is_an_error_not_a_panic() {
        assert!(fields(&[0x12, 0x05, b'a']).is_err());
        assert!(fields(&[0x80]).is_err());
    }
}
