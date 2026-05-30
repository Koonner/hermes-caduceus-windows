use std::sync::{Arc, Mutex};
use serde_json::Value;
use tauri::AppHandle;

pub struct VoiceState {
    pub initialized: bool,
}

impl VoiceState {
    pub fn new() -> Self {
        VoiceState { initialized: false }
    }
}

pub fn init_audio(_state: &Arc<Mutex<VoiceState>>) {
    eprintln!("[VOICE] Audio input not available on this platform");
}

pub fn voice_model_status() -> Result<Value, String> {
    Err("Voice input not supported on this platform".to_string())
}

pub async fn voice_download_model(_app: AppHandle) -> Result<(), String> {
    Err("Voice input not supported on this platform".to_string())
}

pub fn voice_start(_state: &Arc<Mutex<VoiceState>>) -> Result<(), String> {
    Err("Voice input not supported on this platform".to_string())
}

pub fn voice_stop_and_transcribe(_state: &Arc<Mutex<VoiceState>>) -> Result<String, String> {
    Err("Voice input not supported on this platform".to_string())
}
