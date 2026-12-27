use xmlserde_derives::XmlDeserialize;

#[derive(XmlDeserialize, Default, Debug, Clone, PartialEq, Eq, Hash)]
#[xmlserde(root = b"schedule")]
pub struct Schedule {
    #[xmlserde(name = b"day", ty = "child")]
    pub days: Vec<Day>,
}

#[derive(XmlDeserialize, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Day {
    #[xmlserde(name = b"date", ty = "attr")]
    pub date: String,
    #[xmlserde(name = b"room", ty = "child")]
    pub rooms: Vec<Room>,
}

#[derive(XmlDeserialize, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Room {
    #[xmlserde(name = b"name", ty = "attr")]
    pub name: String,
    #[xmlserde(name = b"event", ty = "child")]
    pub events: Vec<crate::pentabarf::Event>,
}

// lists of children (persons, attachments, links) may be omitted when empty
#[derive(XmlDeserialize, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Event {
    #[xmlserde(name = b"id", ty = "attr")]
    pub id: u32,
    #[xmlserde(name = b"guid", ty = "attr")]
    pub guid: String,
    #[xmlserde(name = b"start", ty = "child")]
    pub start: Text,
    #[xmlserde(name = b"duration", ty = "child")]
    pub duration: Text,
    #[xmlserde(name = b"track", ty = "child")]
    pub track: Text,
    #[xmlserde(name = b"title", ty = "child")]
    pub title: Text,
    #[xmlserde(name = b"persons", ty = "child", default = "Persons::default")]
    pub persons: Persons,
    #[xmlserde(name = b"slug", ty = "child")]
    pub slug: Text,
    #[xmlserde(name = b"url", ty = "child")]
    pub url: Text,
    #[xmlserde(name = b"abstract", ty = "child")]
    pub r#abstract: Text,
    #[xmlserde(name = b"attachments", ty = "child", default = "Attachments::default")]
    pub attachments: Attachments,
    #[xmlserde(name = b"links", ty = "child", default = "Links::default")]
    pub links: Links,
}

#[derive(XmlDeserialize, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Text {
    // empty elements e.g. `<abstract></abstract>` have no text
    #[xmlserde(ty = "text", default = "String::new")]
    pub value: String,
}

#[derive(XmlDeserialize, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Persons {
    #[xmlserde(name = b"person", ty = "child")]
    pub persons: Vec<Person>,
}

#[derive(XmlDeserialize, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Person {
    #[xmlserde(name = b"id", ty = "attr")]
    pub id: u32,
    #[xmlserde(ty = "text")]
    pub name: String,
}

#[derive(XmlDeserialize, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Attachments {
    #[xmlserde(name = b"attachment", ty = "child")]
    pub attachments: Vec<Attachment>,
}

#[derive(XmlDeserialize, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Attachment {
    #[xmlserde(name = b"type", ty = "attr")]
    pub r#type: String,
    #[xmlserde(name = b"href", ty = "attr")]
    pub href: String,
}

#[derive(XmlDeserialize, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Links {
    #[xmlserde(name = b"link", ty = "child")]
    pub links: Vec<Link>,
}

#[derive(XmlDeserialize, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Link {
    #[xmlserde(name = b"href", ty = "attr")]
    pub href: String,
    #[xmlserde(ty = "text")]
    pub name: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use xmlserde::xml_deserialize_from_str;

    #[test]
    fn test_event_without_optional_lists() {
        let xml = r#"<schedule>
  <day date="2024-02-03">
    <room name="Janson">
      <event id="1" guid="guid">
        <start>09:30</start>
        <duration>00:20</duration>
        <track>Main Track</track>
        <title>Title</title>
        <slug>slug</slug>
        <url>https://fosdem.org/2024/schedule/event/slug/</url>
        <abstract>Abstract</abstract>
      </event>
    </room>
  </day>
</schedule>"#;
        let schedule: Schedule = xml_deserialize_from_str(xml).unwrap();
        let event = &schedule.days[0].rooms[0].events[0];

        assert!(event.persons.persons.is_empty());
        assert!(event.attachments.attachments.is_empty());
        assert!(event.links.links.is_empty());
    }
}
