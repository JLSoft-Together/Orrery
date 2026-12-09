use super::*;

#[test]
fn table_parses_without_dropping_lines() {
    let r = Registry::standard();
    assert_eq!(r.len(), TABLE.lines().count());
    assert_eq!(r.count(ChannelState::Typed) + r.count(ChannelState::Legacy), r.len());
}

#[test]
fn lookup_by_channel() {
    let r = Registry::standard();
    assert_eq!(r.state("ccm:cmdhist-list"), Some(ChannelState::Typed));
    assert_eq!(r.state("ccm:cmdhist-remove"), Some(ChannelState::Legacy));
    assert_eq!(r.state("ccm:nope"), None);
}
