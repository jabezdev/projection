const SAMPLE: Record<string, string> = { line: 'Holy is the Lord', text: 'Holy is the Lord', title: 'Amazing Grace', name: 'Jane Doe', ref: 'Revelation 4:8', verse: 'For God so loved the world' };

export function sampleFields(fields: Record<string, string>) {
  return { ...SAMPLE, ...Object.fromEntries(Object.entries(fields).filter(([, v]) => v.trim())) };
}

export function hash(text: string) {
  let h = 5381;
  for (let i = 0; i < text.length; i++) h = (h * 33 + text.charCodeAt(i)) | 0;
  return (h >>> 0).toString(36);
}
