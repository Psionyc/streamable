use cpal::traits::DeviceTrait;
use std::sync::Mutex;

/// The state of the audio system
pub struct AudioStreamerState {
    devices: Vec<String>,
    current_device: Option<String>,
    is_streaming: bool,
    stream_url: Option<String>,
    ffmpeg_process: Option<std::process::Child>,
}

impl AudioStreamerState {
    pub fn new() -> Self {
        Self {
            devices: vec![],
            current_device: None,
            is_streaming: false,
            stream_url: None,
            ffmpeg_process: None,
        }
    }

    pub fn toggle_streaming(&mut self) {
        self.is_streaming = !self.is_streaming;
    }

    pub fn set_stream_url(&mut self, url: String) {
        self.stream_url = Some(url);
    }
}

/// Returns a list of available input devices
#[tauri::command]
pub fn get_devices(
    state: tauri::State<'_, Mutex<AudioStreamerState>>,
) -> Result<Vec<String>, String> {
    let host = cpal::default_host();

    let devices: Vec<String> = cpal::traits::HostTrait::input_devices(&host)
        .unwrap()
        .map(|device| {
            device
                .name()
                .unwrap_or_else(|_| "Unknown Device".to_string())
        })
        .collect();

    match state.lock() {
        Ok(mut state) => state.devices = devices.clone(),
        Err(e) => return Err(e.to_string()),
    }

    Ok(devices)
}

#[tauri::command]
pub fn start_streaming(state: tauri::State<'_, Mutex<AudioStreamerState>>, device: String, stream_url: String) -> Result<(), String> {
    let mut state = state.lock().unwrap();

    //Call ffmpeg to create hls stream
    


    state.toggle_streaming();
    state.set_stream_url(stream_url);
    state.current_device = Some(device);
    

    Ok(())
}

#[tauri::command]
pub fn stop_streaming(state: tauri::State<'_, Mutex<AudioStreamerState>>) -> Result<(), String> {
    let mut state = state.lock().unwrap();

    //Call fmmpeg to end the stream using stdin

    state.is_streaming = false;
    state.ffmpeg_process = None;
    state.current_device = None;
    state.stream_url = None;

    Ok(())
}
