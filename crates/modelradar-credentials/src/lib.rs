use std::collections::HashMap;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

const REF_PREFIX: &str = "modelradar/provider/";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CredentialErrorCategory {
    InvalidRef,
    InvalidSecret,
    NotFound,
    PermissionDenied,
    BackendUnavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialError {
    pub category: CredentialErrorCategory,
    pub user_message: String,
    pub safe_diagnostic: String,
}

impl CredentialError {
    fn new(
        category: CredentialErrorCategory,
        user_message: impl Into<String>,
        safe_diagnostic: impl Into<String>,
    ) -> Self {
        Self {
            category,
            user_message: user_message.into(),
            safe_diagnostic: safe_diagnostic.into(),
        }
    }
}

/// Stable OS credential target reference. Never contains a secret value.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CredentialRef(String);

impl CredentialRef {
    pub fn for_provider_config(config_id: &str) -> Result<Self, CredentialError> {
        let bytes = config_id.as_bytes();
        let is_lower_alnum = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
        let valid = bytes.len() >= 3
            && bytes.len() <= 64
            && is_lower_alnum(bytes[0])
            && is_lower_alnum(bytes[bytes.len() - 1])
            && bytes
                .iter()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-');
        if !valid {
            return Err(CredentialError::new(
                CredentialErrorCategory::InvalidRef,
                "Invalid provider configuration identifier.",
                "invalid_credential_ref",
            ));
        }
        Ok(Self(format!("{REF_PREFIX}{config_id}")))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Validates a provider API key received transiently from user input.
/// The returned string is the secret itself; callers must pass it directly to the
/// credential store and never persist it in SQLite, config files, logs or snapshots.
pub fn validate_api_key(raw: &str) -> Result<String, CredentialError> {
    let secret = raw.trim();
    if secret.len() < 8 || secret.len() > 512 {
        return Err(CredentialError::new(
            CredentialErrorCategory::InvalidSecret,
            "API key length is outside the supported range.",
            "invalid_secret_length",
        ));
    }
    if secret.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(CredentialError::new(
            CredentialErrorCategory::InvalidSecret,
            "API key contains unsupported whitespace or control characters.",
            "invalid_secret_characters",
        ));
    }
    Ok(secret.to_owned())
}

/// Diagnostic helper that never exposes secret content or length beyond a coarse bucket.
pub fn redact_secret_marker(secret: &str) -> String {
    let bucket = match secret.len() {
        0..=15 => "short",
        16..=63 => "standard",
        _ => "long",
    };
    format!("<redacted:{bucket}>")
}

pub trait CredentialStore: Send + Sync {
    fn set(&self, reference: &CredentialRef, secret: &str) -> Result<(), CredentialError>;
    fn get(&self, reference: &CredentialRef) -> Result<String, CredentialError>;
    fn delete(&self, reference: &CredentialRef) -> Result<(), CredentialError>;
    fn exists(&self, reference: &CredentialRef) -> Result<bool, CredentialError>;
}

/// In-memory store for contract tests and mock environments. Never used in production.
#[derive(Default)]
pub struct MemoryCredentialStore {
    secrets: Mutex<HashMap<String, String>>,
}

impl CredentialStore for MemoryCredentialStore {
    fn set(&self, reference: &CredentialRef, secret: &str) -> Result<(), CredentialError> {
        let validated = validate_api_key(secret)?;
        self.secrets
            .lock()
            .map_err(|_| {
                CredentialError::new(
                    CredentialErrorCategory::BackendUnavailable,
                    "Credential store is unavailable.",
                    "memory_store_lock_poisoned",
                )
            })?
            .insert(reference.as_str().to_owned(), validated);
        Ok(())
    }

    fn get(&self, reference: &CredentialRef) -> Result<String, CredentialError> {
        self.secrets
            .lock()
            .map_err(|_| {
                CredentialError::new(
                    CredentialErrorCategory::BackendUnavailable,
                    "Credential store is unavailable.",
                    "memory_store_lock_poisoned",
                )
            })?
            .get(reference.as_str())
            .cloned()
            .ok_or_else(|| {
                CredentialError::new(
                    CredentialErrorCategory::NotFound,
                    "Stored credential is missing; re-enter the API key.",
                    "credential_not_found",
                )
            })
    }

    fn delete(&self, reference: &CredentialRef) -> Result<(), CredentialError> {
        let mut map = self.secrets.lock().map_err(|_| {
            CredentialError::new(
                CredentialErrorCategory::BackendUnavailable,
                "Credential store is unavailable.",
                "memory_store_lock_poisoned",
            )
        })?;
        match map.remove(reference.as_str()) {
            Some(_) => Ok(()),
            None => Err(CredentialError::new(
                CredentialErrorCategory::NotFound,
                "Credential was already removed.",
                "credential_not_found",
            )),
        }
    }

    fn exists(&self, reference: &CredentialRef) -> Result<bool, CredentialError> {
        Ok(self
            .secrets
            .lock()
            .map_err(|_| {
                CredentialError::new(
                    CredentialErrorCategory::BackendUnavailable,
                    "Credential store is unavailable.",
                    "memory_store_lock_poisoned",
                )
            })?
            .contains_key(reference.as_str()))
    }
}

#[cfg(windows)]
pub mod windows_store {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;
    use std::slice;

    use super::{CredentialError, CredentialErrorCategory, CredentialRef, CredentialStore};

    const CRED_TYPE_GENERIC: u32 = 1;
    const CRED_PERSIST_LOCAL_MACHINE: u32 = 2;
    const ERROR_NOT_FOUND: u32 = 1168;

    #[repr(C)]
    struct FileTime {
        low: u32,
        high: u32,
    }

    #[repr(C)]
    struct CredentialAttributeW {
        keyword: *mut u16,
        flags: u32,
        value_size: u32,
        value: *mut u8,
    }

    #[repr(C)]
    struct CredentialW {
        flags: u32,
        cred_type: u32,
        target_name: *mut u16,
        comment: *mut u16,
        last_written: FileTime,
        credential_blob_size: u32,
        credential_blob: *mut u8,
        persist: u32,
        attribute_count: u32,
        attributes: *mut CredentialAttributeW,
        target_alias: *mut u16,
        user_name: *mut u16,
    }

    #[link(name = "advapi32")]
    extern "system" {
        fn CredWriteW(credential: *const CredentialW, flags: u32) -> i32;
        fn CredReadW(
            target_name: *const u16,
            cred_type: u32,
            flags: u32,
            credential: *mut *mut CredentialW,
        ) -> i32;
        fn CredDeleteW(target_name: *const u16, cred_type: u32, flags: u32) -> i32;
        fn CredFree(buffer: *const c_void);
    }

    fn to_wide(value: &str) -> Vec<u16> {
        std::ffi::OsStr::new(value)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    fn last_error_diagnostic() -> String {
        std::io::Error::last_os_error()
            .raw_os_error()
            .map(|code| format!("win32_error_{code}"))
            .unwrap_or_else(|| "win32_error_unknown".to_owned())
    }

    fn map_read_or_delete_error() -> CredentialError {
        let diagnostic = last_error_diagnostic();
        if std::io::Error::last_os_error().raw_os_error() == Some(ERROR_NOT_FOUND as i32) {
            CredentialError::new(
                CredentialErrorCategory::NotFound,
                "Stored credential is missing; re-enter the API key.",
                diagnostic,
            )
        } else {
            CredentialError::new(
                CredentialErrorCategory::PermissionDenied,
                "Windows Credential Manager denied access to the credential.",
                diagnostic,
            )
        }
    }

    /// Production store backed by Windows Credential Manager (generic credential target).
    pub struct WindowsCredentialStore;

    impl CredentialStore for WindowsCredentialStore {
        fn set(&self, reference: &CredentialRef, secret: &str) -> Result<(), CredentialError> {
            let validated = super::validate_api_key(secret)?;
            let mut target = to_wide(reference.as_str());
            let mut blob = validated.into_bytes();
            let credential = CredentialW {
                flags: 0,
                cred_type: CRED_TYPE_GENERIC,
                target_name: target.as_mut_ptr(),
                comment: ptr::null_mut(),
                last_written: FileTime { low: 0, high: 0 },
                credential_blob_size: blob.len() as u32,
                credential_blob: blob.as_mut_ptr(),
                persist: CRED_PERSIST_LOCAL_MACHINE,
                attribute_count: 0,
                attributes: ptr::null_mut(),
                target_alias: ptr::null_mut(),
                user_name: ptr::null_mut(),
            };
            if unsafe { CredWriteW(&credential, 0) } == 0 {
                return Err(CredentialError::new(
                    CredentialErrorCategory::PermissionDenied,
                    "Unable to save the API key in Windows Credential Manager.",
                    last_error_diagnostic(),
                ));
            }
            Ok(())
        }

        fn get(&self, reference: &CredentialRef) -> Result<String, CredentialError> {
            let target = to_wide(reference.as_str());
            let mut ptr: *mut CredentialW = ptr::null_mut();
            let ok = unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut ptr) };
            if ok == 0 {
                return Err(map_read_or_delete_error());
            }
            let secret = unsafe {
                let raw = &*ptr;
                let bytes = if raw.credential_blob.is_null() || raw.credential_blob_size == 0 {
                    &[][..]
                } else {
                    slice::from_raw_parts(raw.credential_blob, raw.credential_blob_size as usize)
                };
                let value = String::from_utf8_lossy(bytes).into_owned();
                CredFree(ptr as *const c_void);
                value
            };
            Ok(secret)
        }

        fn delete(&self, reference: &CredentialRef) -> Result<(), CredentialError> {
            let target = to_wide(reference.as_str());
            if unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) } == 0 {
                return Err(map_read_or_delete_error());
            }
            Ok(())
        }

        fn exists(&self, reference: &CredentialRef) -> Result<bool, CredentialError> {
            match self.get(reference) {
                Ok(_) => Ok(true),
                Err(err) if err.category == CredentialErrorCategory::NotFound => Ok(false),
                Err(err) => Err(err),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_SECRET: &str = "sk-test-do-not-use-in-production-123456";

    #[test]
    fn credential_ref_is_scoped_and_validated() {
        let reference = CredentialRef::for_provider_config("provider-config-1").unwrap();
        assert_eq!(reference.as_str(), "modelradar/provider/provider-config-1");
        let generated = CredentialRef::for_provider_config("cfg-a1b2c3d4e5f60718").unwrap();
        assert_eq!(
            generated.as_str(),
            "modelradar/provider/cfg-a1b2c3d4e5f60718"
        );
        assert!(CredentialRef::for_provider_config("../escape").is_err());
        assert!(CredentialRef::for_provider_config("OpenAI").is_err());
        assert!(CredentialRef::for_provider_config("ab").is_err());
    }

    #[test]
    fn api_key_validation_and_redaction_never_leak_secret() {
        assert_eq!(validate_api_key(TEST_SECRET).unwrap(), TEST_SECRET);
        assert!(validate_api_key("short").is_err());
        assert!(validate_api_key("sk-with space-inside").is_err());
        let marker = redact_secret_marker(TEST_SECRET);
        assert!(!marker.contains("sk-test"));
    }

    #[test]
    fn memory_store_round_trip_delete_and_error_messages_are_safe() {
        let store = MemoryCredentialStore::default();
        let reference = CredentialRef::for_provider_config("cfg-one").unwrap();
        assert!(!store.exists(&reference).unwrap());
        store.set(&reference, TEST_SECRET).unwrap();
        assert!(store.exists(&reference).unwrap());
        assert_eq!(store.get(&reference).unwrap(), TEST_SECRET);
        store.delete(&reference).unwrap();
        let err = store.get(&reference).unwrap_err();
        assert_eq!(err.category, CredentialErrorCategory::NotFound);
        assert!(!format!("{err:?}").contains(TEST_SECRET));
    }
}
