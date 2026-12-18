use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct NdiStatus {
    pub receivers: i32,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RecordStatus {
    pub path: String,
    pub seconds: u64,
    pub frames: u64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct FeedStatus {
    pub id: String,
    pub ndi: Option<NdiStatus>,
    pub recording: Option<RecordStatus>,
    pub viewers: usize,
}
