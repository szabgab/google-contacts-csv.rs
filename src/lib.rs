use std::path::Path;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
#[serde(deny_unknown_fields)]
pub struct Record {
    #[serde(rename = "First Name")]
    pub first_name: String,

    #[serde(rename = "Middle Name")]
    pub middle_name: String,

    #[serde(rename = "Last Name")]
    pub last_name: String,

    #[serde(rename = "Phonetic First Name")]
    pub phonetic_first_name: String,

    #[serde(rename = "Phonetic Middle Name")]
    pub phonetic_middle_name: String,

    #[serde(rename = "Phonetic Last Name")]
    pub phonetic_last_name: String,

    #[serde(rename = "Name Prefix")]
    pub name_prefix: String,

    #[serde(rename = "Name Suffix")]
    pub name_suffix: String,

    #[serde(rename = "Nickname")]
    pub nickname: String,

    #[serde(rename = "File As")]
    pub file_as: String,

    #[serde(rename = "Organization Name")]
    pub organization_name: String,

    #[serde(rename = "Organization Title")]
    pub organization_title: String,

    #[serde(rename = "Organization Department")]
    pub organization_department: String,

    #[serde(rename = "Birthday")]
    pub birthday: String,

    #[serde(rename = "Notes")]
    pub notes: String,

    #[serde(rename = "Photo")]
    pub photo: String,

    #[serde(rename = "Labels")]
    pub labels: String,

    #[serde(rename = "E-mail 1 - Label")]
    pub email_1_label: String,

    #[serde(rename = "E-mail 1 - Value")]
    pub email_1_value: String,

    #[serde(rename = "E-mail 2 - Label")]
    pub email_2_label: String,

    #[serde(rename = "E-mail 2 - Value")]
    pub email_2_value: String,

    #[serde(rename = "E-mail 3 - Label")]
    pub email_3_label: String,

    #[serde(rename = "E-mail 3 - Value")]
    pub email_3_value: String,

    #[serde(rename = "E-mail 4 - Label")]
    pub email_4_label: String,

    #[serde(rename = "E-mail 4 - Value")]
    pub email_4_value: String,

    #[serde(rename = "Phone 1 - Label")]
    pub phone_1_label: String,

    #[serde(rename = "Phone 1 - Value")]
    pub phone_1_value: String,

    #[serde(rename = "Phone 2 - Label")]
    pub phone_2_label: String,

    #[serde(rename = "Phone 2 - Value")]
    pub phone_2_value: String,

    #[serde(rename = "Phone 3 - Label")]
    pub phone_3_label: String,

    #[serde(rename = "Phone 3 - Value")]
    pub phone_3_value: String,

    #[serde(rename = "Phone 4 - Label")]
    pub phone_4_label: String,

    #[serde(rename = "Phone 4 - Value")]
    pub phone_4_value: String,

    #[serde(rename = "Phone 5 - Label", default)]
    pub phone_5_label: String,

    #[serde(rename = "Phone 5 - Value", default)]
    pub phone_5_value: String,

    #[serde(rename = "Address 1 - Label")]
    pub address_1_label: String,

    #[serde(rename = "Address 1 - Formatted")]
    pub address_1_formatted: String,

    #[serde(rename = "Address 1 - Street")]
    pub address_1_street: String,

    #[serde(rename = "Address 1 - City")]
    pub address_1_city: String,

    #[serde(rename = "Address 1 - PO Box")]
    pub address_1_po_box: String,

    #[serde(rename = "Address 1 - Region")]
    pub address_1_region: String,

    #[serde(rename = "Address 1 - Postal Code")]
    pub address_1_postal_code: String,

    #[serde(rename = "Address 1 - Country")]
    pub address_1_country: String,

    #[serde(rename = "Address 1 - Extended Address")]
    pub address_1_extended_address: String,

    #[serde(rename = "Address 2 - Label")]
    pub address_2_label: String,

    #[serde(rename = "Address 2 - Formatted")]
    pub address_2_formatted: String,

    #[serde(rename = "Address 2 - Street")]
    pub address_2_street: String,

    #[serde(rename = "Address 2 - City")]
    pub address_2_city: String,

    #[serde(rename = "Address 2 - PO Box")]
    pub address_2_po_box: String,

    #[serde(rename = "Address 2 - Region")]
    pub address_2_region: String,

    #[serde(rename = "Address 2 - Postal Code")]
    pub address_2_postal_code: String,

    #[serde(rename = "Address 2 - Country")]
    pub address_2_country: String,

    #[serde(rename = "Address 2 - Extended Address")]
    pub address_2_extended_address: String,

    #[serde(rename = "Relation 1 - Label")]
    pub relation_1_label: String,

    #[serde(rename = "Relation 1 - Value")]
    pub relation_1_value: String,

    #[serde(rename = "Website 1 - Label")]
    pub website_1_label: String,

    #[serde(rename = "Website 1 - Value")]
    pub website_1_value: String,

    #[serde(rename = "Event 1 - Label")]
    pub event_1_label: String,

    #[serde(rename = "Event 1 - Value")]
    pub event_1_value: String,

    #[serde(rename = "Custom Field 1 - Label")]
    pub custom_field_1_label: String,

    #[serde(rename = "Custom Field 1 - Value")]
    pub custom_field_1_value: String,
}

/// Reads Google Contacts from the CSV file at `path` and returns the parsed records.
pub fn read_google_contacts<P: AsRef<Path>>(path: P) -> Result<Vec<Record>, csv::Error> {
    let mut rdr = csv::Reader::from_path(path)?;
    rdr.deserialize().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::ErrorKind;

    #[test]
    fn it_works() {
        let result = 42;
        assert_eq!(result, 42);
    }

    #[test]
    fn read_nonexistent_file_returns_not_found_error() {
        let err = read_google_contacts("non_existent_contacts_file.csv")
            .expect_err("expected error when reading a non-existent file");

        match err.kind() {
            csv::ErrorKind::Io(io_err) => assert_eq!(io_err.kind(), ErrorKind::NotFound),
            other => panic!("expected IO NotFound error, got: {other:?}"),
        }
    }

    fn assert_sample_contact(path: &str) {
        let records = read_google_contacts(path)
            .unwrap_or_else(|err| panic!("should read {path}: {err}"));

        assert_eq!(records.len(), 1);
        let contact = &records[0];
        assert_eq!(contact.first_name, "Foo");
        assert_eq!(contact.middle_name, "");
        assert_eq!(contact.last_name, "Bar");
        assert_eq!(contact.labels, "Friend ::: * myContacts");
        assert_eq!(contact.email_1_label, "* ");
        assert_eq!(contact.email_1_value, "foo@bar.com");
        assert_eq!(contact.phone_1_value, "+1 101 202 3456");
        assert_eq!(contact.phone_5_label, "");
        assert_eq!(contact.phone_5_value, "");
    }

    #[test]
    fn read_contacts_2026_12_06_csv() {
        assert_sample_contact("contacts_2026_12_06.csv");
    }

    #[test]
    fn read_contacts_2025_07_06_csv() {
        assert_sample_contact("contacts_2025_07_06.csv");
    }

    #[test]
    fn read_readme_returns_deserialize_error() {
        let err = read_google_contacts("README.md")
            .expect_err("expected error when reading README.md as contacts CSV");

        assert!(
            matches!(err.kind(), csv::ErrorKind::Deserialize { .. }),
            "expected Deserialize error, got: {:?}",
            err.kind()
        );
    }
}
