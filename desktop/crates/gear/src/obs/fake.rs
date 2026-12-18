use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::Message;

pub(crate) async fn serve(password: Option<&'static str>) -> (u16, tokio::sync::mpsc::UnboundedReceiver<Value>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let (seen, requests) = tokio::sync::mpsc::unbounded_channel();
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let seen = seen.clone();
            tokio::spawn(async move {
                let Ok(mut socket) = tokio_tungstenite::accept_async(stream).await else { return };
                let hello = match password {
                    Some(_) => json!({ "op": 0, "d": { "rpcVersion": 1, "authentication": { "challenge": "c", "salt": "s" } } }),
                    None => json!({ "op": 0, "d": { "rpcVersion": 1 } }),
                };
                socket.send(Message::text(hello.to_string())).await.unwrap();
                let Some(Ok(Message::Text(identify))) = socket.next().await else { return };
                let identify: Value = serde_json::from_str(identify.as_str()).unwrap();
                if let Some(password) = password {
                    if identify["d"]["authentication"] != json!(super::auth::answer(password, "s", "c")) {
                        let _ = socket.close(None).await;
                        return;
                    }
                }
                socket.send(Message::text(json!({ "op": 2, "d": { "negotiatedRpcVersion": 1 } }).to_string())).await.unwrap();
                while let Some(Ok(Message::Text(text))) = socket.next().await {
                    let request: Value = serde_json::from_str(text.as_str()).unwrap();
                    let d = &request["d"];
                    let data = match d["requestType"].as_str().unwrap() {
                        "GetSceneList" => json!({ "currentProgramSceneName": "Camera", "scenes": [{ "sceneName": "Lyrics", "sceneIndex": 0 }, { "sceneName": "Camera", "sceneIndex": 1 }] }),
                        "GetStreamStatus" => json!({ "outputActive": true }),
                        "GetRecordStatus" => json!({ "outputActive": false }),
                        _ => Value::Null,
                    };
                    let ok = d["requestData"]["sceneName"] != "Missing";
                    let reply = json!({ "op": 7, "d": { "requestType": d["requestType"], "requestId": d["requestId"], "requestStatus": { "result": ok, "code": if ok { 100 } else { 600 }, "comment": "No scene was found" }, "responseData": data } });
                    socket.send(Message::text(reply.to_string())).await.unwrap();
                    let _ = seen.send(request);
                }
            });
        }
    });
    (port, requests)
}
