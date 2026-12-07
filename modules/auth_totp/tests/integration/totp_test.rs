use crisol_module_auth_totp::services::{Base32, Totp, TotpProvisioning, TotpSecret};

/// RFC 6238's SHA-1 key, `12345678901234567890`.
fn rfc_totp() -> Totp {
    Totp::new(b"12345678901234567890".to_vec())
}

#[test]
fn codes_match_the_rfc_test_vectors() {
    let totp = rfc_totp();
    assert_eq!(totp.hotp(0), 755_224, "RFC 4226, counter 0");
    assert_eq!(totp.hotp(1), 287_082, "RFC 4226, counter 1");
    assert_eq!(totp.hotp(9), 520_489, "RFC 4226, counter 9");
    assert_eq!(
        totp.code(1_111_111_109 / 30),
        "081804",
        "RFC 6238, T = 1111111109"
    );
    assert_eq!(
        totp.code(1_234_567_890 / 30),
        "005924",
        "RFC 6238, T = 1234567890"
    );
}

#[test]
fn a_code_matches_within_the_window_only() {
    let totp = rfc_totp();
    let now = 1_234_567_890;
    assert_eq!(
        totp.matches(5924, now, Totp::WINDOW, Totp::TIMESTEP),
        Some(41_152_263)
    );
    assert_eq!(
        totp.matches(5924, now + 30, Totp::WINDOW, Totp::TIMESTEP),
        Some(41_152_263)
    );
    assert_eq!(
        totp.matches(5924, now + 95, Totp::WINDOW, Totp::TIMESTEP),
        None
    );
    assert_eq!(totp.matches(123, now, Totp::WINDOW, Totp::TIMESTEP), None);
}

#[test]
fn base32_round_trips_and_tolerates_how_people_type_keys() {
    assert_eq!(
        Base32::encode(b"12345678901234567890"),
        "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ"
    );
    assert_eq!(Base32::encode(b"f"), "MY");
    assert_eq!(Base32::decode("my======"), Some(b"f".to_vec()));
    assert_eq!(
        Base32::decode("GEZD GNBV GY3T QOJQ GEZD GNBV GY3T QOJQ"),
        Some(b"12345678901234567890".to_vec())
    );
    assert_eq!(Base32::decode("not base32!"), None);
    let secret = TotpSecret::generate().unwrap();
    assert_eq!(secret.split(' ').count(), 8, "{secret}");
    assert_eq!(Base32::decode(&secret).unwrap().len(), TotpSecret::BYTES);
}

#[test]
fn the_provisioning_url_and_its_qr_code_carry_the_secret() {
    let url = TotpProvisioning::url("erp.example.com", "ana@example.com", "abcd efgh");
    assert_eq!(
        url,
        "otpauth://totp/erp.example.com:ana@example.com?secret=ABCDEFGH&issuer=erp.example.com&algorithm=SHA1&digits=6&period=30"
    );
    let image = TotpProvisioning::qr_code(&url).unwrap();
    assert!(image.starts_with("data:image/svg+xml;base64,"));
}
