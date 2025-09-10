use std::sync::Mutex;

use serde::Serialize;

#[derive(Serialize)]
pub struct AuthState {
    is_authenticated: bool,
    access_token: Option<String>,
    user_id: Option<String>,
    username: Option<String>,
}

impl AuthState {
    pub fn new() -> Self {
        Self {
            is_authenticated: false,
            access_token: None,
            user_id: None,
            username: None,
        }
    }
}


#[tauri::command]
pub fn authenticate(
    state: tauri::State<'_, Mutex<AuthState>>,
    username: String,
    access_token: String,
    user_id: String,
) -> Result<(), String> {
    let mut state = state.lock().unwrap();

    state.is_authenticated = true;
    state.username = Some(username);
    state.access_token = Some(access_token);
    state.user_id = Some(user_id);

    Ok(())
}


#[tauri::command]
pub fn retrive_authentication(state: tauri::State<'_, Mutex<AuthState>>) -> Result<AuthState, String> {
    let value = state.lock().unwrap();
    Ok(AuthState {
        user_id: value.user_id.clone(),
        username: value.username.clone(),
        access_token: value.access_token.clone(),
        is_authenticated: value.is_authenticated,
    })
}
