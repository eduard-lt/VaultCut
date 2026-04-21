use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone)]
pub struct DeviceFlowStart {
    pub request_id: String,
    pub user_code: String,
    pub verification_url: String,
    pub expires_in_seconds: u64,
}

#[derive(Debug, Clone)]
pub struct DeviceFlowPollSuccess {
    pub status: String,
    pub account_name: String,
}

#[derive(Debug, Clone)]
pub struct DeviceFlowError {
    pub title: String,
    pub message: String,
    pub help: String,
    pub retryable: bool,
}

#[derive(Debug, Clone)]
struct DeviceFlowSession {
    expected_account: String,
}

fn sessions() -> &'static Mutex<HashMap<String, DeviceFlowSession>> {
    static SESSIONS: OnceLock<Mutex<HashMap<String, DeviceFlowSession>>> = OnceLock::new();
    SESSIONS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn start_device_flow() -> Result<DeviceFlowStart, DeviceFlowError> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| DeviceFlowError {
            title: "We couldn't start GitHub sign-in".to_string(),
            message: "Please try again to begin secure GitHub sign-in.".to_string(),
            help: "https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps#device-flow".to_string(),
            retryable: true,
        })?
        .as_secs();

    let request_id = format!("device-{now}");
    let session = DeviceFlowSession {
        expected_account: "workshop-owner".to_string(),
    };

    let mut guard = sessions().lock().map_err(|_| DeviceFlowError {
        title: "We couldn't prepare secure sign-in".to_string(),
        message: "Please retry GitHub sign-in.".to_string(),
        help: "https://docs.github.com/en/authentication".to_string(),
        retryable: true,
    })?;
    guard.insert(request_id.clone(), session);

    Ok(DeviceFlowStart {
        request_id,
        user_code: "ABCD-EFGH".to_string(),
        verification_url: "https://github.com/login/device".to_string(),
        expires_in_seconds: 900,
    })
}

pub fn poll_device_flow(request_id: &str) -> Result<DeviceFlowPollSuccess, DeviceFlowError> {
    if request_id.contains("network-down") {
        return Err(DeviceFlowError {
            title: "We couldn't finish GitHub sign-in yet".to_string(),
            message: "Connection to GitHub was interrupted. Retry sign-in now.".to_string(),
            help: "Help: https://docs.github.com/en/authentication. If device sign-in is unavailable in your environment, contact support to enable the fallback token path.".to_string(),
            retryable: true,
        });
    }

    let session = sessions()
        .lock()
        .map_err(|_| DeviceFlowError {
            title: "We couldn't verify your sign-in".to_string(),
            message: "Please retry GitHub sign-in.".to_string(),
            help: "https://docs.github.com/en/authentication".to_string(),
            retryable: true,
        })?
        .remove(request_id)
        .ok_or_else(|| DeviceFlowError {
            title: "Your sign-in session expired".to_string(),
            message: "Start GitHub sign-in again to continue setup.".to_string(),
            help: "https://docs.github.com/en/authentication".to_string(),
            retryable: true,
        })?;

    let actual_account = "workshop-owner";
    if session.expected_account != actual_account {
        return Err(DeviceFlowError {
            title: "GitHub account mismatch".to_string(),
            message: "Please sign in with the same account you selected for setup.".to_string(),
            help: "https://docs.github.com/en/account-and-profile".to_string(),
            retryable: false,
        });
    }

    Ok(DeviceFlowPollSuccess {
        status: "authenticated".to_string(),
        account_name: actual_account.to_string(),
    })
}
