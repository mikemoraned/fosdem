//! Workaround until FOSDEM publishes the Pentabarf schedule for a year
//! (see https://git.fosdem.org/FOSDEM/website/issues/34): fetch the pretalx
//! schedule JSON and write it out in the Pentabarf XML format read by `import_events`.

use std::{collections::HashMap, fs, path::PathBuf};

use clap::Parser;
use quick_xml::{
    events::{BytesDecl, BytesText, Event},
    Writer,
};
use serde::Deserialize;
use tracing::info;
use url::Url;

/// Convert a pretalx schedule JSON into a Pentabarf XML file
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// FOSDEM year to fetch
    #[arg(short, long)]
    year: u32,

    /// where to write the Pentabarf xml file
    #[arg(short, long)]
    output: PathBuf,
}

#[derive(Deserialize, Debug)]
struct Pretalx {
    schedule: PretalxSchedule,
}

#[derive(Deserialize, Debug)]
struct PretalxSchedule {
    base_url: Url,
    conference: Conference,
}

#[derive(Deserialize, Debug)]
struct Conference {
    rooms: Vec<Room>,
    days: Vec<Day>,
}

#[derive(Deserialize, Debug)]
struct Room {
    name: String,
    description: String,
}

#[derive(Deserialize, Debug)]
struct Day {
    date: String,
    rooms: HashMap<String, Vec<Talk>>,
}

#[derive(Deserialize, Debug)]
struct Talk {
    id: u32,
    guid: String,
    code: String,
    start: String,
    duration: String,
    title: String,
    track: Option<String>,
    r#abstract: Option<String>,
    persons: Vec<Person>,
    links: Vec<Resource>,
    attachments: Vec<Resource>,
}

#[derive(Deserialize, Debug)]
struct Person {
    code: String,
    name: String,
    public_name: Option<String>,
}

#[derive(Deserialize, Debug)]
struct Resource {
    title: String,
    url: String,
    r#type: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let args = Args::parse();
    let url = format!(
        "https://pretalx.fosdem.org/fosdem-{}/p/schedule.json",
        args.year
    );
    info!("Fetching {}", url);
    let json = reqwest::blocking::get(&url)?.error_for_status()?.text()?;
    let pretalx: Pretalx = serde_json::from_str(&json)?;

    let xml = to_pentabarf(&pretalx, args.year)?;
    fs::write(&args.output, xml)?;
    info!("Wrote {:?}", args.output);

    Ok(())
}

fn to_pentabarf(pretalx: &Pretalx, year: u32) -> Result<String, Box<dyn std::error::Error>> {
    let conference = &pretalx.schedule.conference;
    let mut writer = Writer::new_with_indent(Vec::new(), b' ', 2);
    writer.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))?;
    writer.create_element("schedule").write_inner_content(|w| {
        for day in &conference.days {
            w.create_element("day")
                .with_attribute(("date", day.date.as_str()))
                .write_inner_content(|w| {
                    // follow pretalx's room ordering, skipping rooms with no talks that day
                    for room in &conference.rooms {
                        let Some(talks) = day.rooms.get(&room.name) else {
                            continue;
                        };
                        w.create_element("room")
                            .with_attribute(("name", room.description.as_str()))
                            .write_inner_content(|w| {
                                for talk in talks {
                                    write_event(w, talk, year, &pretalx.schedule.base_url)?;
                                }
                                Ok(())
                            })?;
                    }
                    Ok(())
                })?;
        }
        Ok(())
    })?;
    Ok(String::from_utf8(writer.into_inner())?)
}

fn write_event(
    w: &mut Writer<Vec<u8>>,
    talk: &Talk,
    year: u32,
    base_url: &Url,
) -> std::io::Result<()> {
    let slug = format!("{}-{}", talk.code, slugify(&talk.title));
    let url = format!("https://fosdem.org/{}/schedule/event/{}/", year, slug);
    w.create_element("event")
        .with_attribute(("id", talk.id.to_string().as_str()))
        .with_attribute(("guid", talk.guid.as_str()))
        .write_inner_content(|w| {
            text_element(w, "start", &talk.start)?;
            text_element(w, "duration", &talk.duration)?;
            text_element(w, "slug", &slug)?;
            text_element(w, "url", &url)?;
            text_element(w, "title", &talk.title)?;
            text_element(w, "track", talk.track.as_deref().unwrap_or_default())?;
            text_element(
                w,
                "abstract",
                talk.r#abstract.as_deref().unwrap_or_default(),
            )?;
            w.create_element("persons").write_inner_content(|w| {
                for person in &talk.persons {
                    let name = person.public_name.as_deref().unwrap_or(&person.name);
                    w.create_element("person")
                        .with_attribute(("id", person_id(&person.code).to_string().as_str()))
                        .write_text_content(BytesText::new(name))?;
                }
                Ok(())
            })?;
            w.create_element("attachments").write_inner_content(|w| {
                for attachment in &talk.attachments {
                    // attachment urls are relative to the pretalx site
                    let href = base_url
                        .join(&attachment.url)
                        .map(String::from)
                        .unwrap_or_else(|_| attachment.url.clone());
                    w.create_element("attachment")
                        .with_attribute(("type", attachment.r#type.as_str()))
                        .with_attribute(("href", href.as_str()))
                        .write_text_content(BytesText::new(&attachment.title))?;
                }
                Ok(())
            })?;
            w.create_element("links").write_inner_content(|w| {
                for link in &talk.links {
                    w.create_element("link")
                        .with_attribute(("href", link.url.as_str()))
                        .write_text_content(BytesText::new(&link.title))?;
                }
                Ok(())
            })?;
            Ok(())
        })?;
    Ok(())
}

fn text_element(w: &mut Writer<Vec<u8>>, name: &str, text: &str) -> std::io::Result<()> {
    w.create_element(name)
        .write_text_content(BytesText::new(text))?;
    Ok(())
}

/// Pentabarf person ids are numeric, but pretalx uses 6 character codes (e.g. `37RA83`);
/// these are base-36, so map them to a stable number (36^6 fits in a u32)
fn person_id(code: &str) -> u32 {
    u32::from_str_radix(code, 36).unwrap_or(0)
}

/// Approximates how FOSDEM derives the title part of event slugs,
/// e.g. "Let's put Cristal everywhere - How to" -> "lets_put_cristal_everywhere_-_how_to".
/// Talks with a custom slug on fosdem.org can't be predicted from pretalx data.
fn slugify(title: &str) -> String {
    let ascii = deunicode::deunicode(title).to_lowercase();
    let kept: String = ascii
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '_' | '-'))
        .collect();
    kept.split_whitespace()
        .collect::<Vec<_>>()
        .join("_")
        .chars()
        .take(80)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use content::pentabarf::Schedule;
    use xmlserde::xml_deserialize_from_str;

    const SAMPLE: &str = r#"{
      "schedule": {
        "base_url": "https://pretalx.fosdem.org",
        "conference": {
          "rooms": [
            {"name": "janson", "description": "Janson"},
            {"name": "k1105", "description": "K.1.105 (La Fontaine)"}
          ],
          "days": [{
            "date": "2027-01-30",
            "rooms": {
              "janson": [{
                "id": 13562,
                "guid": "01bf9f29-fc02-5acc-ba5b-6a82405f8e46",
                "code": "ECYXKH",
                "start": "09:30",
                "duration": "00:20",
                "title": "Welcome to FOSDEM 2027 & <friends>",
                "track": "Main Track",
                "abstract": null,
                "persons": [{"code": "37RA83", "name": "staff", "public_name": "FOSDEM Staff"}],
                "links": [{"title": "Repo", "url": "https://example.com/repo", "type": "related"}],
                "attachments": [{"title": "Code", "url": "/media/code.zip", "type": "related"}]
              }]
            }
          }]
        }
      }
    }"#;

    #[test]
    fn test_converts_to_expected_pentabarf() {
        let pretalx: Pretalx = serde_json::from_str(SAMPLE).unwrap();
        let xml = to_pentabarf(&pretalx, 2027).unwrap();

        let expected = r#"<?xml version="1.0" encoding="UTF-8"?>
<schedule>
  <day date="2027-01-30">
    <room name="Janson">
      <event id="13562" guid="01bf9f29-fc02-5acc-ba5b-6a82405f8e46">
        <start>09:30</start>
        <duration>00:20</duration>
        <slug>ECYXKH-welcome_to_fosdem_2027_friends</slug>
        <url>https://fosdem.org/2027/schedule/event/ECYXKH-welcome_to_fosdem_2027_friends/</url>
        <title>Welcome to FOSDEM 2027 &amp; &lt;friends&gt;</title>
        <track>Main Track</track>
        <abstract></abstract>
        <persons>
          <person id="194428803">FOSDEM Staff</person>
        </persons>
        <attachments>
          <attachment type="related" href="https://pretalx.fosdem.org/media/code.zip">Code</attachment>
        </attachments>
        <links>
          <link href="https://example.com/repo">Repo</link>
        </links>
      </event>
    </room>
  </day>
</schedule>"#;
        assert_eq!(xml, expected);
    }

    #[test]
    fn test_output_can_be_read_as_pentabarf() {
        let pretalx: Pretalx = serde_json::from_str(SAMPLE).unwrap();
        let xml = to_pentabarf(&pretalx, 2027).unwrap();

        assert!(xml_deserialize_from_str::<Schedule>(&xml).is_ok());
    }

    #[test]
    fn test_person_id_is_base36() {
        assert_eq!(person_id("10"), 36);
        assert_eq!(person_id("ZZZZZZ"), 36u32.pow(6) - 1);
    }

    #[test]
    fn test_slugify_matches_fosdem_style() {
        assert_eq!(slugify("Welcome to FOSDEM 2026"), "welcome_to_fosdem_2026");
        assert_eq!(
            slugify("CryptPad updates: latest in private real-time collaboration"),
            "cryptpad_updates_latest_in_private_real-time_collaboration"
        );
        assert_eq!(
            slugify(
                "Let's put Cristal everywhere - How to embed wikis in heterogeneous web platforms"
            ),
            "lets_put_cristal_everywhere_-_how_to_embed_wikis_in_heterogeneous_web_platforms"
        );
        assert_eq!(
            slugify("Cloudillo — Beyond Self-Hosting: Building a New Generation of Collaborative Applications"),
            "cloudillo_--_beyond_self-hosting_building_a_new_generation_of_collaborative_appl"
        );
    }
}
