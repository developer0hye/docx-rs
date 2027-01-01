use std::io::Read;
use std::str::FromStr;

use super::*;

pub(crate) fn ignore_element<R: Read>(el: XMLElement, ignore: XMLElement, r: &mut EventReader<R>) {
    if ignore == el {
        // Missing end tags must also terminate the skip on EOF or parser error.
        for event in r.flatten() {
            if let XmlEvent::EndElement { name, .. } = event {
                let e = XMLElement::from_str(&name.local_name).unwrap();
                if e == ignore {
                    break;
                }
            }
        }
    }
}
