//! In-app updater (0.2+).
//!
//! Polls the same `updates.json` feed endpoint and verifies signatures with
//! the same minisign public key as the 0.1.x Tauri updater, so the rollout is
//! transparent to the website. Distribution format changes from an NSIS
//! installer to a portable zip containing `trigr.exe`.

use std::cmp::Ordering;
use std::io::Cursor;
use std::path::PathBuf;

use minisign_verify::{PublicKey, Signature};
use serde::Deserialize;

/// Public key of the trigr release keypair (base64 body line of the
/// minisign public key shown in tauri.conf.json for 0.1.x). Public data.
const PUBKEY_LINE: &str = "RWQ+iIFE+k0/yXIvduHRYG0ZuzGs47cM2ii6+EYDNNp/ienetZHpoai3";

pub const UPDATER_ENDPOINT: &str = "https://trigr.pancake.wtf/updates.json";

#[derive(Debug, Deserialize)]
pub struct Feed {
    pub version: String,
    #[serde(default)]
    pub notes: String,
    pub platforms: std::collections::HashMap<String, PlatformEntry>,
}

#[derive(Debug, Deserialize)]
pub struct PlatformEntry {
    pub url: String,
    pub signature: String,
}

/// True when `candidate` is newer than `current` (plain x.y.z compare).
pub fn is_newer(candidate: &str, current: &str) -> bool {
    semver_cmp(candidate, current) == Ordering::Greater
}

/// x.y.z comparison; tolerates a leading "v" and pre-release suffixes sort
/// before their release ("0.3.0-rc1" < "0.3.0").
fn semver_cmp(a: &str, b: &str) -> Ordering {
    fn parts(v: &str) -> [u64; 3] {
        let core = v.trim().trim_start_matches('v').split(['-', '+']).next().unwrap_or("");
        let mut out = [0u64; 3];
        for (i, p) in core.split('.').enumerate().take(3) {
            out[i] = p.parse().unwrap_or(0);
        }
        out
    }
    let (pa, pb) = (parts(a), parts(b));
    for i in 0..3 {
        match pa[i].cmp(&pb[i]) {
            Ordering::Equal => continue,
            other => return other,
        }
    }
    // equal core: a pre-release tag sorts LOWER than plain release
    let pre_a = a.contains(['-', '+']);
    let pre_b = b.contains(['-', '+']);
    match (pre_a, pre_b) {
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        _ => Ordering::Equal,
    }
}

/// Fetch + parse the feed. Fails soft: caller treats any error as "no update".
pub fn fetch_feed(endpoint: &str) -> Result<Feed, String> {
    let mut res = ureq::get(endpoint)
        .call()
        .map_err(|e| format!("feed fetch failed: {e}"))?;
    let body = res
        .body_mut()
        .read_to_vec()
        .map_err(|e| format!("feed read failed: {e}"))?;
    serde_json::from_slice(&body).map_err(|e| format!("feed parse failed: {e}"))
}

/// Extract the base64 payload line of a minisign text signature.
/// Handles the two-line form (single sig) and accepts the classic 4-line
/// tauri layout by taking the first line that decodes as an ed25519 sig.
fn first_sig_line(sig_text: &str) -> Option<&str> {
    sig_text
        .lines()
        .find(|l| l.len() >= 80 && l.starts_with('R'))
}

pub fn decode_pubkey() -> Result<PublicKey, String> {
    PublicKey::from_base64(PUBKEY_LINE).map_err(|e| format!("bad embedded pubkey: {e}"))
}

/// Verify zip bytes against the minisign signature text from the feed.
pub fn verify_signature(data: &[u8], sig_text: &str) -> Result<(), String> {
    let pk = decode_pubkey()?;
    let line = first_sig_line(sig_text).ok_or("no signature line found")?;
    let sig = Signature::from_base64(line).map_err(|e| format!("bad signature: {e}"))?;
    pk.verify(data, &sig, false)
        .map_err(|e| format!("signature verification FAILED: {e}"))
}

/// Pull the zip artifact named in the feed's windows entry and verify it.
pub fn download_verified(feed: &Feed) -> Result<(PathBuf, Vec<u8>), String> {
    let entry = feed
        .platforms
        .get("windows-x86_64")
        .ok_or("feed has no windows-x86_64 entry")?;
    let mut res = ureq::get(&entry.url)
        .call()
        .map_err(|e| format!("artifact download failed: {e}"))?;
    let bytes = res
        .body_mut()
        .read_to_vec()
        .map_err(|e| format!("artifact read failed: {e}"))?;
    // Feed signatures are base64(text sig); decode then verify.
    use base64::Engine as _;
    let sig_text = String::from_utf8(
        decode_b64(&entry.signature).ok_or("feed signature is not valid base64")?,
    )
    .map_err(|_| "feed signature is not valid UTF-8")?;
    verify_signature(&bytes, &sig_text)?;
    Ok((PathBuf::from(&entry.url), bytes))
}

fn decode_b64(s: &str) -> Option<Vec<u8>> {
    // tiny std-only base64 decoder to avoid a dependency
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    fn val(c: u8) -> Option<u32> {
        TABLE.iter().position(|t| *t == c).map(|p| p as u32)
    }
    let mut out = Vec::new();
    let mut acc: u32 = 0;
    let mut bits = 0u32;
    for c in s.bytes().filter(|b| !b"=\r\n ".contains(b)) {
        let v = val(c)?;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((acc >> bits) & 0xff) as u8);
        }
    }
    Some(out)
}

/// Extract `trigr.exe` from the verified zip bytes and atomically replace the
/// running binary: current -> `<name>.old`, new -> current path. Caller then
/// restarts. Returns the new exe path.
pub fn apply_update(zip_bytes: &[u8]) -> Result<PathBuf, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(zip_bytes))
        .map_err(|e| format!("not a valid zip: {e}"))?;
    let mut exe_bytes = None;
    for i in 0..archive.len() {
        let mut f = archive.by_index(i).map_err(|e| e.to_string())?;
        if f.name().ends_with("trigr.exe") || f.name().ends_with("trigr") {
            let mut buf = Vec::with_capacity(f.size() as usize);
            std::io::copy(&mut f, &mut buf).map_err(|e| e.to_string())?;
            exe_bytes = Some(buf);
            break;
        }
    }
    let exe_bytes = exe_bytes.ok_or("trigr.exe not found in update zip")?;

    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = current.parent().ok_or("exe has no parent dir")?.to_path_buf();
    let name = current
        .file_name()
        .ok_or("exe has no file name")?
        .to_path_buf();

    let new_tmp = dir.join(format!(".{}.new", name.to_string_lossy()));
    let old_tmp = dir.join(format!(".{}.old", name.to_string_lossy()));
    std::fs::write(&new_tmp, &exe_bytes).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&old_tmp);
    std::fs::rename(&current, &old_tmp).map_err(|e| format!("cannot move running exe: {e}"))?;
    std::fs::rename(&new_tmp, &current)
        .map_err(|e| format!("cannot install updated exe: {e}"))?;
    Ok(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_compare() {
        assert!(is_newer("0.3.0", "0.2.0"));
        assert!(is_newer("0.2.10", "0.2.9"));
        assert!(is_newer("1.0.0", "0.9.9"));
        assert!(!is_newer("0.2.0", "0.2.1"));
        assert!(!is_newer("0.2.0", "0.2.0"));
        assert!(is_newer("0.2.0", "0.2.0-rc1"));
        assert!(is_newer("v0.3.0", "0.2.9"));
        assert!(!is_newer("0.2.0-rc1", "0.2.0"));
    }

    #[test]
    fn picks_first_signature_line() {
        let sig = "untrusted comment: signature from trigr secret key\nRWSxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\nuntrusted comment: timestamp:1\tfile:trigr.zip\nRUyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy\n";
        let line = first_sig_line(sig).unwrap();
        assert!(line.starts_with("RWS"));
    }

    #[test]
    fn feed_parses() {
        let json = r#"{"version":"0.3.0","notes":"n","platforms":{"windows-x86_64":{"url":"https://x/z.zip","signature":"AAAA"}}}"#;
        let feed: Feed = serde_json::from_str(json).unwrap();
        assert_eq!(feed.version, "0.3.0");
        assert!(feed.platforms.contains_key("windows-x86_64"));
    }

    #[test]
    fn base64_decode_round_trip() {
        assert_eq!(decode_b64("aGVsbG8="), Some(b"hello".to_vec()));
        assert_eq!(decode_b64("A A A A"), None);
    }
}
