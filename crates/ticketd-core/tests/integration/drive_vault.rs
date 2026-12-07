use ticketd_core::drive::{CredentialStore, DriveCredential, PlatformCredentialStore};

/// Without a Secret Service, Drive names the missing keyring instead of asking
/// for a sign-in that would fail again at save. A child process gets a session
/// bus address with nothing behind it.
#[cfg(target_os = "linux")]
#[test]
fn a_missing_keyring_is_named_rather_than_reauthorized() {
    use ticketd_core::drive::DriveErrorKind;
    const CHILD: &str = "TICKETD_DRIVE_VAULT_NO_BUS";
    if std::env::var_os(CHILD).is_some() {
        let id = uuid::Uuid::new_v4().to_string();
        let credential = DriveCredential {
            client_id: "synthetic-client".into(),
            client_secret: None,
            refresh_token: "ticketd-synthetic-not-a-google-token".into(),
        };
        let saved = PlatformCredentialStore.save(&id, &credential).unwrap_err();
        let Err(loaded) = PlatformCredentialStore.load(&id) else {
            panic!("loaded a credential without a keyring");
        };
        for error in [saved, loaded] {
            assert_eq!(error.kind, DriveErrorKind::KeyringUnavailable);
            assert_eq!(error.message, ticketd_core::source::NO_KEYRING);
        }
        return;
    }
    let directory = tempfile::tempdir().unwrap();
    let result = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "drive_vault::a_missing_keyring_is_named_rather_than_reauthorized",
        ])
        .env(CHILD, "1")
        .env(
            "DBUS_SESSION_BUS_ADDRESS",
            format!("unix:path={}", directory.path().join("no-bus").display()),
        )
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&result.stdout);
    assert!(
        result.status.success() && stdout.contains("1 passed"),
        "{stdout}{}",
        String::from_utf8_lossy(&result.stderr)
    );
}

/// Explicit operator-session smoke check; ordinary tests never change the OS vault.
#[test]
#[ignore = "requires an unlocked OS-user credential store; run explicitly for platform verification"]
fn platform_vault_is_shared_by_independent_processes() {
    const CHILD_ID: &str = "TICKETD_DRIVE_VAULT_SMOKE_ID";
    if let Ok(id) = std::env::var(CHILD_ID) {
        let value = PlatformCredentialStore.load(&id).unwrap();
        assert_eq!(value.refresh_token, "ticketd-synthetic-not-a-google-token");
        assert_eq!(value.client_id, "synthetic-client");
        return;
    }
    let id = uuid::Uuid::new_v4().to_string();
    PlatformCredentialStore
        .save(
            &id,
            &DriveCredential {
                client_id: "synthetic-client".into(),
                client_secret: None,
                refresh_token: "ticketd-synthetic-not-a-google-token".into(),
            },
        )
        .unwrap();
    let result = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "drive_vault::platform_vault_is_shared_by_independent_processes",
            "--ignored",
        ])
        .env(CHILD_ID, &id)
        .output();
    let cleanup = keyring::Entry::new("ticketd.google-drive.v1", &id)
        .unwrap()
        .delete_credential();
    let result = result.unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    cleanup.unwrap();
}
