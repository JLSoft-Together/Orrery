pub use term_proto::control::*;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    const FIXTURE: &str = include_str!("../tests/fixtures/pty-control.json");

    #[test]
    fn parses_init() {
        let m = parse_line(r#"{"t":"init","token":"abc","origins":["http://127.0.0.1:4317"],"appVersion":"3.4.0"}"#);
        assert_eq!(
            m,
            Some(MainToCore::Init {
                token: "abc".into(),
                origins: vec!["http://127.0.0.1:4317".into()],
                app_version: "3.4.0".into()
            })
        );
    }

    #[test]
    fn unknown_or_broken_lines_are_dropped() {
        assert_eq!(parse_line(r#"{"t":"future-thing"}"#), None);
        assert_eq!(parse_line("not json"), None);
    }

    #[test]
    fn encodes_listening() {
        assert_eq!(encode(&CoreToMain::Listening { port: 4242 }), "{\"t\":\"listening\",\"port\":4242}\n");
    }

    #[test]
    fn fixture_main_to_core_all_parse_and_invalid_are_refused() {
        let v: Value = serde_json::from_str(FIXTURE).unwrap();
        for msg in v["mainToCore"].as_array().unwrap() {
            assert!(parse_value(msg).is_some(), "valid fixture refused: {msg}");
        }
        for msg in v["invalidMainToCore"].as_array().unwrap() {
            assert!(parse_value(msg).is_none(), "invalid fixture accepted: {msg}");
        }
        let resolved = v["mainToCore"].as_array().unwrap().iter().find_map(|m| match parse_value(m) {
            Some(MainToCore::Resolved(r)) if r.si.is_some() => Some(r),
            _ => None,
        });
        let r = resolved.unwrap();
        assert_eq!(r.env, vec![("ORRERY_SI_NONCE".to_owned(), "00112233445566778899aabbccddeeff".to_owned())]);
        assert_eq!(r.agent_session, None);
    }

    #[test]
    fn account_missing_flag_is_parsed_and_defaults_false() {
        let line = |extra: &str| format!(r#"{{"t":"resolved","rid":"r","ok":true,"id":"x","file":"f","args":[],"env":{{}},"cwd":"/"{extra}}}"#);
        let Some(MainToCore::Resolved(on)) = parse_line(&line(r#","accountMissing":true"#)) else { panic!() };
        let Some(MainToCore::Resolved(off)) = parse_line(&line("")) else { panic!() };
        assert!(on.account_missing);
        assert!(!off.account_missing);
    }

    #[test]
    fn env_keeps_main_order() {
        let m = parse_line(r#"{"t":"resolved","rid":"r","ok":true,"id":"x","file":"f","args":[],"env":{"Z":"1","A":"2","m":"3"},"cwd":"/"}"#);
        let Some(MainToCore::Resolved(r)) = m else { panic!() };
        let keys: Vec<_> = r.env.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, ["Z", "A", "m"]);
    }

    #[test]
    fn core_to_main_shapes_match_fixture() {
        let v: Value = serde_json::from_str(FIXTURE).unwrap();
        let fixture = v["coreToMain"].as_array().unwrap();
        let ours = [
            CoreToMain::Listening { port: 50123 },
            CoreToMain::Spawned { id: "6f1c1d2e-0000-4000-8000-000000000001".into(), pid: 4242 },
            CoreToMain::Exited { id: "6f1c1d2e-0000-4000-8000-000000000002".into(), code: 3221225794 },
            CoreToMain::Exited { id: "6f1c1d2e-0000-4000-8000-000000000002".into(), code: -1073741502 },
            CoreToMain::Removed { id: "6f1c1d2e-0000-4000-8000-000000000001".into() },
            CoreToMain::Cwd { rid: "c-1".into(), id: "6f1c1d2e-0000-4000-8000-000000000001".into(), cwd: "/Users/me/work/app/src".into() },
        ];
        for m in ours {
            assert!(fixture.contains(&m.to_value()), "not in fixture: {}", m.to_value());
        }
    }

    #[test]
    fn splitter_handles_chunks_cr_blank_and_oversize() {
        let mut s = LineSplitter::default();
        assert!(s.push(b"{\"t\":\"cen").is_empty());
        assert_eq!(s.push(b"sus\"}\r\n\n{\"t\":\"kill-all\"}\n"), vec![Some(MainToCore::Census), Some(MainToCore::KillAll)]);
        let big = vec![b'x'; LINE_MAX + 10];
        assert!(s.push(&big).is_empty());
        assert_eq!(s.push(b"tail\n{\"t\":\"shutdown\"}\n"), vec![None, Some(MainToCore::Shutdown)]);
    }
}
