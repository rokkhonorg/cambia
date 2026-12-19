use cambia_core::handler::parse_log_bytes;

// Real logs from the OPSnet/Logchecker test suite
const EAC: &str = include_str!("data/eac.log");
const XLD: &str = include_str!("data/xld.log");
const WHIPPER: &str = include_str!("data/whipper.log");

#[test]
fn malformed_logs_are_rejected() {
    let cases = [
        (
            EAC,
            "correction                      : 738",
            "correction                      : 99999999999999999999",
        ),
        (
            EAC,
            "        1  |  0:00.00 |",
            "        99999999999  |  0:00.00 |",
        ),
        (
            EAC,
            "Accurately ripped (confidence 1)  [60840BFB]",
            "Accurately ripped (confidence 99999999999)  [60840BFB]",
        ),
        (
            XLD,
            "Read offset correction  : 102",
            "Read offset correction  : 99999999999999999999",
        ),
        (
            XLD,
            "        1  | 00:00:32 |",
            "        99999999999  | 00:00:32 |",
        ),
        (
            XLD,
            "confidence 191+191/1213",
            "confidence 191+191/99999999999",
        ),
        (
            XLD,
            "End of status report",
            "End of status report\n\nTrack 01\n    Filename : /a.flac\n",
        ),
        (WHIPPER, "Start: 00:00:00", "Start: 0"),
        (WHIPPER, "Start: 00:00:00", "Start: 1.5:00:00"),
        (WHIPPER, "Start: 00:00:00", "Start: -1:120:00"),
        (WHIPPER, "Start: 00:00:00", "Start: 1e3:00:00"),
        (WHIPPER, "Pre-gap length: 00:02:00", "Pre-gap length: 0"),
    ];
    for (log, from, to) in cases {
        assert!(parse_log_bytes(Vec::new(), log.as_bytes()).is_ok());
        assert!(log.contains(from), "{from:?} is not in the log");
        let error = parse_log_bytes(Vec::new(), log.replace(from, to).as_bytes()).err();
        assert_eq!(
            error.map(|error| error.message).as_deref(),
            Some("Malformed log"),
            "{to:?}"
        );
    }
}

#[test]
fn unreadable_whipper_version_does_not_panic() {
    let log = WHIPPER.replace(
        "whipper 0.7.4.dev76",
        "whipper 99999999999999999999.7.4.dev76",
    );
    assert!(parse_log_bytes(Vec::new(), log.as_bytes()).is_ok());
}
