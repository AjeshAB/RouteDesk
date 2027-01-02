//! Reading a message as mail servers pass it on.

use mail_parser::{HeaderValue, Message, MessageParser, MimeHeaders};

/// Smallest picture that is kept if it is part of the text. Smaller ones are
/// logos in signatures.
const SMALLEST_INLINE_PICTURE: usize = 20 * 1024;
/// Most message ids that are looked at. Long conversations quote many.
const MAX_REFERENCES: usize = 50;

/// A file that came with a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attachment {
    /// Its name, without a path.
    pub name: String,
    /// What is in it.
    pub content: Vec<u8>,
}

/// A message that somebody sent to us. All of it is written by a stranger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingEmail {
    /// Its `Message-ID`, with angle brackets.
    pub message_id: Option<String>,
    /// Address of the sender, in small letters. Anyone can write any address here.
    pub address: String,
    /// Name of the sender.
    pub name: Option<String>,
    /// Subject line.
    pub subject: String,
    /// The text, including what it quotes.
    pub text: String,
    /// The `Message-ID`s that it answers, the closest last.
    pub answers: Vec<String>,
    /// Whether a program sent it: a holiday notice, a newsletter or a message about
    /// a failed delivery. Answering one could go back and forth for ever.
    pub is_automatic: bool,
    /// Whether our mail server found that the address of the sender is false.
    pub is_forged: bool,
    /// Whether our mail server confirmed the address of the sender (DMARC passed).
    /// Without a result from our server, it is not confirmed.
    pub is_verified: bool,
    /// Files that came with it.
    pub attachments: Vec<Attachment>,
}

impl IncomingEmail {
    /// Reads a message. Returns nothing if it has no sender.
    pub fn read(message: &[u8]) -> Option<Self> {
        let message = MessageParser::default().parse(message)?;
        let from = message.from()?.first()?;
        let address = clean(from.address()?).to_lowercase();
        if !address.contains('@') {
            return None;
        }
        Some(Self {
            message_id: message.message_id().and_then(bracketed),
            name: from.name().map(clean).filter(|name| !name.is_empty()),
            subject: clean(message.subject().unwrap_or_default()),
            text: text_of(&message),
            answers: ids_it_answers(&message),
            is_automatic: is_automatic(&message, &address),
            is_forged: is_forged(&message),
            is_verified: is_verified(&message),
            attachments: attachments_of(&message),
            address,
        })
    }
}

/// Makes one line of some text. The database refuses zero bytes.
fn clean(text: &str) -> String {
    let text = text.replace(|character: char| character.is_control(), " ");
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Every readable part, one after the other. HTML is turned into plain text.
fn text_of(message: &Message) -> String {
    let parts = (0..message.text_body_count()).filter_map(|index| message.body_text(index));
    let text = parts.collect::<Vec<_>>().join("\n");
    text.replace("\r\n", "\n").replace(['\0', '\r'], "")
}

/// Puts an id in angle brackets, unless it holds something that could break a
/// header when we quote it.
fn bracketed(id: &str) -> Option<String> {
    let id = id.trim().trim_matches(['<', '>']);
    let is_plain = |character: char| character.is_ascii_graphic() && !"<>".contains(character);
    (!id.is_empty() && id.len() <= 250 && id.chars().all(is_plain)).then(|| format!("<{id}>"))
}

fn ids_it_answers(message: &Message) -> Vec<String> {
    let listed = |value: &HeaderValue| -> Vec<String> {
        match value {
            HeaderValue::Text(id) => bracketed(id).into_iter().collect(),
            HeaderValue::TextList(ids) => ids.iter().filter_map(|id| bracketed(id)).collect(),
            _ => Vec::new(),
        }
    };
    let mut ids = listed(message.references());
    ids.extend(listed(message.in_reply_to()));
    let skipped = ids.len().saturating_sub(MAX_REFERENCES);
    ids.split_off(skipped)
}

/// The text of the topmost header with this name, in small letters.
fn header(message: &Message, name: &str) -> Option<String> {
    let header = message
        .headers()
        .iter()
        .find(|header| header.name().eq_ignore_ascii_case(name))?;
    let raw = message.raw_message();
    let value = raw.get(header.offset_start as usize..header.offset_end as usize)?;
    Some(clean(&String::from_utf8_lossy(value)).to_lowercase())
}

fn is_automatic(message: &Message, address: &str) -> bool {
    let person = address.split('@').next().unwrap_or_default();
    header(message, "Auto-Submitted").is_some_and(|value| !value.starts_with("no"))
        || header(message, "Precedence")
            .is_some_and(|value| ["bulk", "junk", "list", "auto_reply"].contains(&value.as_str()))
        || header(message, "Return-Path").is_some_and(|value| value == "<>")
        || header(message, "List-Id").is_some()
        || header(message, "X-Autoreply").is_some()
        || ["mailer-daemon", "postmaster"].contains(&person)
}

/// Only the topmost result counts. It is from our own server, while the ones below
/// can be part of a forgery.
fn is_forged(message: &Message) -> bool {
    header(message, "Authentication-Results").is_some_and(|value| value.contains("dmarc=fail"))
}

/// Like [`is_forged`], only the topmost result counts.
fn is_verified(message: &Message) -> bool {
    header(message, "Authentication-Results").is_some_and(|value| value.contains("dmarc=pass"))
}

fn attachments_of(message: &Message) -> Vec<Attachment> {
    let kept = message.attachments().filter_map(|part| {
        let content = part.contents();
        let is_in_text = part.content_id().is_some()
            && part
                .content_disposition()
                .is_none_or(|disposition| !disposition.is_attachment());
        if content.is_empty() || (is_in_text && content.len() < SMALLEST_INLINE_PICTURE) {
            return None;
        }
        let name = clean(part.attachment_name()?);
        let name = name.rsplit(['/', '\\']).next()?.trim().to_owned();
        (!name.is_empty()).then(|| Attachment {
            name,
            content: content.to_vec(),
        })
    });
    kept.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(message: &str) -> IncomingEmail {
        IncomingEmail::read(message.replace('\n', "\r\n").as_bytes()).unwrap()
    }

    #[test]
    fn reads_sender_text_and_what_it_answers() {
        let email = read(
            "From: =?utf-8?q?Ravi_Kum=C3=A1r?= <Ravi@Example.com>\n\
             Subject: Re: No\n  internet\n\
             Message-ID: <new@example.com>\n\
             References: <one@acme.example> <two@acme.example>\n\
             In-Reply-To: <two@acme.example>\n\
             Content-Type: text/html; charset=utf-8\n\n\
             <p>It is <b>down</b></p><p>again</p>",
        );
        assert_eq!(email.address, "ravi@example.com");
        assert_eq!(email.name.as_deref(), Some("Ravi Kumár"));
        assert_eq!(email.subject, "Re: No internet");
        assert_eq!(email.message_id.as_deref(), Some("<new@example.com>"));
        assert_eq!(email.answers.last().unwrap(), "<two@acme.example>");
        assert!(email.text.contains("It is down"), "{}", email.text);
        assert!(!email.is_automatic && !email.is_forged && !email.is_verified);
    }

    #[test]
    fn recognises_what_programs_send() {
        for header in [
            "Auto-Submitted: auto-replied",
            "Precedence: bulk",
            "Return-Path: <>",
            "List-Id: News <news.example.com>",
        ] {
            let message = format!("{header}\nFrom: a@example.com\nSubject: Away\n\nI am away.");
            assert!(read(&message).is_automatic, "{header}");
        }
        let person = "Auto-Submitted: no\nReturn-Path: <a@example.com>\nFrom: a@example.com\n\nHi";
        assert!(!read(person).is_automatic);
    }

    #[test]
    fn trusts_only_the_result_of_our_own_server() {
        let own = "Authentication-Results: mx.acme.example; spf=fail; dmarc=fail\n";
        let other = "Authentication-Results: mx.evil.example; dmarc=pass\n";
        let rest = "From: a@example.com\n\nHi";
        assert!(read(&format!("{own}{other}{rest}")).is_forged);
        assert!(!read(&format!("{other}{own}{rest}")).is_forged);
        assert!(!read(&format!("{own}{other}{rest}")).is_verified);
        assert!(read(&format!("{other}{own}{rest}")).is_verified);
    }

    #[test]
    fn keeps_files_but_not_logos() {
        let email = read(
            "From: a@example.com\nMIME-Version: 1.0\n\
             Content-Type: multipart/mixed; boundary=x\n\n\
             --x\nContent-Type: text/plain\n\nSee the picture.\n\
             --x\nContent-Type: image/png; name=logo.png\nContent-ID: <logo>\n\
             Content-Disposition: inline; filename=logo.png\n\nsmall\n\
             --x\nContent-Type: text/plain; name=\"../speed.txt\"\n\
             Content-Disposition: attachment; filename=\"../speed.txt\"\n\n100 Mbps\n--x--\n",
        );
        let names: Vec<_> = email
            .attachments
            .iter()
            .map(|it| it.name.as_str())
            .collect();
        assert_eq!(names, ["speed.txt"]);
        assert!(email.text.starts_with("See the picture."));
    }

    #[test]
    fn leaves_out_what_has_no_sender() {
        assert_eq!(IncomingEmail::read(b"Subject: x\r\n\r\nHi"), None);
        assert_eq!(IncomingEmail::read(b""), None);
    }
}
