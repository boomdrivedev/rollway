//! Whether new work may start in a drive is the host's to know, so no text of a
//! standing holds it.

use rollway_rules::{NewWork, Standing};
use time::OffsetDateTime;

#[test]
fn no_text_of_a_standing_holds_new_work() {
    let plain = serde_json::to_string(&Standing::default()).unwrap();
    let answers = [
        NewWork::Starts,
        NewWork::Joining {
            since: OffsetDateTime::UNIX_EPOCH,
        },
        NewWork::Unknown {
            why: "the file does not read".to_owned(),
        },
    ];
    for new_work in answers {
        let standing = Standing {
            new_work,
            ..Standing::default()
        };
        let text = serde_json::to_string(&standing).unwrap();
        assert_eq!(text, plain, "{:?}", standing.new_work);
        let read: Standing = serde_json::from_str(&text).unwrap();
        assert_eq!(read.new_work, NewWork::Starts);
    }
}
