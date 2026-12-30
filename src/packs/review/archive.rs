//! Only the approvals in the final marketplace ledger crossed the cutover.
//! The current ten records additionally pin the exact public signature. The
//! two superseded releases retained their signed bytes on installed devices,
//! while the ledger kept only the package tuple and reviewer. All twelve
//! still need a valid wallet signature over the recorded EIP-191 digest
//! and current membership. There were no wallet withdrawals at cutover.
use super::Approval;
use crate::files::unhex;

pub(super) fn digest(approval: &Approval) -> Option<Vec<u8>> {
    if approval.seal.v != 2 || approval.seal.key != "0xcf7925847590b58331147569b6c1d703edfdaf95" {
        return None;
    }
    let (digest, signature) = match (&*approval.plugin, &*approval.version, &*approval.sha256) {
        ("drop", "1.0.0", "4e9f94dd40501aa1286efbe6fbda9a0b4d07132a5e00823901e454f0bc5ebe5e") => (
            "79e304c1f925448ee9d7b215f0517911b52d52da173745d4cef35d688d9f34e0",
            Some("5aeaeac965f9ca29876563978b0ed910b3eb6dea79ea9e8ec981f01a85804e78"),
        ),
        ("lovart", "1.0.0", "798f606b5f2fcb17b7918f8b03bed652eb28010504a62ae4b1150654f5f34ce8") => (
            "f340fe8fe46e1c3ecf37de32d948b2a3f497583ce74688ab3f30c28da79e9fca",
            Some("ea148d3a7292a66241e9678d1e3429b15ba3f955fb52e2e413f0cb5bec61d1c7"),
        ),
        ("obs", "1.1.0", "b29a46b0e9fa5e1e7498707f4198a71f2f4b5ac33ae57516dd040d1e2176191c") => (
            "77773ad5302e13a969a75c45dc3c990e796e5cda4615c81db1ccb42bd87309e7",
            Some("905eecd83aa295acd6cb4043ba107aa26967f5499b3350fdfdd7175e147fa587"),
        ),
        ("oldschoolrunescape", "1.0.2", "bbf3cdd72667675fe25d08b1083a931d47ff1d7a89cff10a2cb7b1ea2f502265") => {
            ("4e58d2d59e1bc5e67d902e870793f393f229f3673510bf8f1845d8d2eec0225d", None)
        }
        ("oldschoolrunescape", "1.2.1", "b6449e61698c12a1ea7a510f31137f3994044bf33e44fff35ba5a068cfaaca94") => (
            "266fda4b155ed5bd680eb2faac6e1c5ffb87903259d49b6de370ebf0e3b24bfd",
            Some("4f687b353eb5fce6f672cdba3ea0a0701fec169a65742fc5a232965088c56254"),
        ),
        ("powertyping", "1.0.0", "6fa38f254c803db2da7307f2102d666f9f588c908bb185830f735df0177198ce") => (
            "08b796ce31352f12cb5b6c900036711ea7bdffb975235113bc8f4ad784cc22da",
            Some("0bebf97fe56f08210790bf38cb86c639efd5625e90c0b0a5a5063df79588ed90"),
        ),
        ("sharelocation", "1.0.0", "b0a4034412fdffad5dc79ccc9fbfb26142af2916e2574a8a14fec2e1b9340143") => (
            "0d4c92e8eb51478e1ee9c085e0a184928f75a7a72d6355400426f75e1c6c524e",
            Some("f55d1eb94ed9ed0a8adbd8b0946825f14e05129d324a9f68b00f87ed0bcd4a36"),
        ),
        ("torrents", "1.0.0", "65ea2c4c7bf734c4d85c8f9e0aab39a756233d4f166448a5e786325e994d670d") => (
            "32d68f1810ffc23f4097ee6a3fcc5eea1c5c9814cbf478a5244afaa64f5a00ef",
            Some("f0a0081d688197c410903215501f8b64c748aa70680c30e1620567ed99edc645"),
        ),
        ("twitch", "1.1.0", "0a9716d8a204c6531b4cc775bb9f0035eb0e3e51aafb7040d1a18d31fa13b3e6") => (
            "b325679943edd7eba2a53174f15a153dcc380df5aa383c44c03749b72e579e00",
            Some("b7d19eedcf6128df694408f5c6cfe1dc6e4ea7d34dded0e5e98fe03ce3e31628"),
        ),
        ("vault", "1.0.0", "d188c2008eed39f09957e4cffac4b5a13a240bb3416272c4d776b1466416432a") => {
            ("b0edb668cd95528a2c3396d43dbbc4b97e888bbd970898cce470914951103a64", None)
        }
        ("vault", "1.0.1", "941949b599738a90d6faa79d7cc3ed77ef37ae09f7d4825ba43cd90250f4a431") => (
            "e5190d5d44bed5c3d3005d24926a8169c10f0c9503b21d367c47ab37c72d2022",
            Some("d3c93696eb50726aed9a01484f0943a720973710f69148cf3d823d959e4b7b57"),
        ),
        ("youtubelive", "1.1.0", "696ae9ac290297eef2bceaedcefa7b3c7cf8519dcf9a449e12925fde43393d59") => (
            "6f71f669f4f0fe7c08f467676a15ef56ba45d78cf4279be10278b17b40fbb1c1",
            Some("fa54b72bd7f28fb38c290b1756dc662ef58c1f561707a32db7a83b438eb56cb5"),
        ),
        _ => return None,
    };
    if signature.is_some_and(|expected| super::super::installed::hash(approval.seal.sig.as_bytes()) != expected) {
        return None;
    }
    unhex(digest)
}
