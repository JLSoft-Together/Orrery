use core_serve::{ToastLocale, ToastText};

use super::text::text;
use crate::core::HostCore;

pub const COMMAND_MAX: usize = 80;

const HIDDEN: &str = "••••";
const MYSQL_TOOLS: [&str; 5] = ["mysql", "mysqldump", "mysqladmin", "mariadb", "mariadb-dump"];
const CURL_SWITCHES: &str = "sSkLvfiIqgGN46#";

#[derive(Clone, Copy)]
enum Tool {
    Curl,
    Mysql,
}

fn words(command: &str) -> Vec<Vec<(usize, usize)>> {
    let mut segments = vec![Vec::new()];
    let mut chars = command.char_indices().peekable();
    let (mut start, mut quote, mut before) = (None, None, ' ');
    while let Some((at, c)) = chars.next() {
        let next = chars.peek().map(|(_, n)| *n);
        if let Some(q) = quote {
            if c == q {
                quote = None;
            } else if c == '\\' && q == '"' {
                chars.next();
            }
            continue;
        }
        let continued = c == '\\' && matches!(next, Some('\n' | '\r'));
        let redirect = c == '&' && (before == '>' || next == Some('>'));
        let ends_segment = !redirect && matches!(c, '\n' | ';' | '|' | '&' | '(' | ')' | '`');
        before = c;
        if continued || ends_segment || c.is_whitespace() {
            if let (Some(from), Some(last)) = (start.take(), segments.last_mut()) {
                last.push((from, at));
            }
            if ends_segment {
                segments.push(Vec::new());
            }
            if continued {
                chars.next();
            }
            continue;
        }
        start.get_or_insert(at);
        if c == '\'' || c == '"' {
            quote = Some(c);
        } else if c == '\\' {
            chars.next();
        }
    }
    if let (Some(from), Some(last)) = (start, segments.last_mut()) {
        last.push((from, command.len()));
    }
    segments
}

fn hide_after(word: &str, keep: usize) -> String {
    let head = &word[..keep];
    let open = ['\'', '"'].into_iter().find(|q| head.matches(*q).count() % 2 == 1);
    format!("{head}{HIDDEN}{}", open.map(String::from).unwrap_or_default())
}

fn hide_login(word: &str, from: usize) -> Option<String> {
    word[from..].find(':').map(|colon| hide_after(word, from + colon + 1))
}

fn curl_login_at(word: &str) -> Option<usize> {
    for long in ["--user", "--proxy-user"] {
        if let Some(rest) = word.strip_prefix(long) {
            return match rest.chars().next() {
                None => Some(word.len()),
                Some('=') => Some(long.len() + 1),
                Some(_) => None,
            };
        }
    }
    let cluster = word.strip_prefix('-')?;
    let at = cluster.find(['u', 'U'])?;
    cluster[..at].chars().all(|c| CURL_SWITCHES.contains(c)).then_some(at + 2)
}

fn unquoted(word: &str) -> &str {
    word.trim_matches(['\'', '"'])
}

fn nested(word: &str) -> Option<String> {
    let quote = word.chars().next().filter(|q| matches!(q, '\'' | '"'))?;
    let inner = word.strip_prefix(quote)?.strip_suffix(quote)?;
    inner.contains(char::is_whitespace).then(|| format!("{quote}{}{quote}", hide_logins(inner)))
}

fn tool_of(word: &str) -> Option<Tool> {
    let name = unquoted(word).rsplit('/').next()?;
    if name == "curl" {
        return Some(Tool::Curl);
    }
    MYSQL_TOOLS.contains(&name).then_some(Tool::Mysql)
}

fn hide_logins(command: &str) -> String {
    let mut out = String::with_capacity(command.len());
    let mut copied = 0;
    for segment in words(command) {
        let (mut tool, mut login_next) = (None, false);
        for (from, to) in segment {
            let word = &command[from..to];
            let hidden = if std::mem::take(&mut login_next) {
                hide_login(word, 0)
            } else {
                match tool {
                    Some(Tool::Curl) => match curl_login_at(word) {
                        Some(at) if at >= word.len() => {
                            login_next = true;
                            None
                        }
                        Some(at) => hide_login(word, at),
                        None => nested(word),
                    },
                    Some(Tool::Mysql) if word.starts_with("-p") && word.len() > 2 => Some(hide_after(word, 2)),
                    Some(Tool::Mysql) => nested(word),
                    None => {
                        tool = tool_of(word);
                        nested(word)
                    }
                }
            };
            if let Some(hidden) = hidden {
                out.push_str(&command[copied..from]);
                out.push_str(&hidden);
                copied = to;
            }
        }
    }
    out.push_str(&command[copied..]);
    out
}

pub fn one_line(command: &str) -> String {
    let flat: String = hide_logins(command).split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| !c.is_control()).collect();
    let masked = crate::remote::push_content::mask_text(&flat);
    if masked.chars().count() <= COMMAND_MAX {
        return masked;
    }
    format!("{}…", masked.chars().take(COMMAND_MAX - 1).collect::<String>())
}

pub fn title(core: &HostCore, command: &str, code: i64, ms: u64) -> String {
    let locale = core.locale();
    if core.services().share_on() {
        return text(&locale).hidden_toast.to_owned();
    }
    let lang = if locale.starts_with("vi") { ToastLocale::Vi } else { ToastLocale::En };
    ToastText(lang).shell_title(code, ms, &one_line(command))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::temp_core;

    #[test]
    fn the_command_is_one_masked_line_of_at_most_80_characters() {
        assert_eq!(one_line("npm run \\\n  build"), "npm run \\ build");
        let secret = format!("curl -H 'Authorization: Bearer {}' https://x.dev", "sk-ant-api03-".to_owned() + &"aB3".repeat(12));
        let shown = one_line(&secret);
        assert!(shown.starts_with("curl") && !shown.contains("aB3aB3"), "{shown}");
        assert!(!one_line("API_KEY=hunter2hunter2 ./deploy.sh").contains("hunter2"));
        let long = one_line(&"word ".repeat(60));
        assert_eq!((long.chars().count(), long.ends_with('…')), (COMMAND_MAX, true));
    }

    #[test]
    fn curl_and_mysql_passwords_are_hidden_and_the_user_stays() {
        for (command, shown) in [
            ("curl -u admin:hunter2 https://x.dev", "curl -u admin:•••• https://x.dev"),
            ("curl -su admin:hunter2 x.dev", "curl -su admin:•••• x.dev"),
            ("curl -uadmin:hunter2 x.dev", "curl -uadmin:•••• x.dev"),
            ("curl --user admin:hunter2 x.dev", "curl --user admin:•••• x.dev"),
            ("curl --user=admin:hunter2 x.dev", "curl --user=admin:•••• x.dev"),
            ("curl -u 'admin:hunter two' x.dev", "curl -u 'admin:••••' x.dev"),
            ("curl --user=\"admin:hunter2\" x.dev", "curl --user=\"admin:••••\" x.dev"),
            ("curl \\\n  -u admin:hunter2 x.dev", "curl \\ -u admin:•••• x.dev"),
            ("cd /tmp && /usr/bin/curl -u a:hunter2;echo ok", "cd /tmp && /usr/bin/curl -u a:••••;echo ok"),
            ("sh -c 'curl -u a:hunter2 x'", "sh -c 'curl -u a:•••• x'"),
            ("mysql -u root -phunter2 db", "mysql -u root -p•••• db"),
            ("mysqldump -h db -phunter2 app > a.sql", "mysqldump -h db -p•••• app > a.sql"),
            ("docker exec db mariadb -p'hunter two'", "docker exec db mariadb -p••••"),
        ] {
            assert_eq!(one_line(command), shown, "{command}");
        }
    }

    #[test]
    fn ports_and_other_commands_keep_their_flags() {
        for command in [
            "docker run -p 8080:80 nginx",
            "docker run -p 3306:3306 mysql",
            "serve -p3000",
            "ssh -p22 me@host",
            "docker run -u 1000:1000 alpine",
            "git push -u origin feat:main",
            "mysql -u root -p db",
            "mysql -P3307 -h db",
            "curl x.dev | xargs -u a:b echo",
            "curl -u admin https://x.dev:8080/a",
        ] {
            assert_eq!(one_line(command), command, "{command}");
        }
    }

    #[test]
    fn the_title_has_the_result_the_exit_code_and_the_time_and_share_mode_hides_it() {
        let (core, dir) = temp_core("shell-notice");
        let got = title(&core, "cargo test", 101, 75_000);
        assert!(got.contains("exit 101") && got.contains("15 ") && got.ends_with(": cargo test"), "{got}");
        core.services().set_share(true);
        assert_eq!(title(&core, "cargo test", 0, 1000), text(&core.locale()).hidden_toast);
        let _ = std::fs::remove_dir_all(dir);
    }
}
