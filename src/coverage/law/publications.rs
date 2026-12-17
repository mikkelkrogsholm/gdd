//! Fixed EU Publications Office endpoints. No project data enters a request.
use super::{Law, formex, read_xml};
use serde::Deserialize;
use std::io::{self, Cursor};
use std::time::Duration;
use ureq::Agent;
use zip::ZipArchive;

const OFFICE: &str = "https://publications.europa.eu";

fn client() -> Agent {
    Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .https_only(true)
        .max_redirects(0)
        .build()
        .into()
}

#[derive(Deserialize)]
struct Search {
    results: Results,
}
#[derive(Deserialize)]
struct Results {
    bindings: Vec<Binding>,
}
#[derive(Deserialize)]
struct Binding {
    id: Identifier,
}
#[derive(Deserialize)]
struct Identifier {
    value: String,
}

fn latest(law: &Law, data: &[u8]) -> io::Result<String> {
    let result: Search = serde_json::from_slice(data)?;
    let prefix = format!("0{}-", law.act());
    let mut newest = None;
    for row in result.results.bindings {
        let id = row.id.value;
        if !id.strip_prefix(&prefix).is_some_and(formex::valid_date) {
            return Err(io::Error::other(
                "Unexpected consolidation identifier from the EU index.",
            ));
        }
        if newest.as_ref().is_none_or(|value| &id > value) {
            newest = Some(id);
        }
    }
    newest
        .filter(|id| id.as_str() >= law.celex())
        .ok_or_else(|| {
            io::Error::other("EU index has no consolidation as recent as the reviewed source.")
        })
}

pub(super) fn discover(law: &Law) -> io::Result<String> {
    let query = format!(
        "PREFIX cdm: <http://publications.europa.eu/ontology/cdm#> \
         SELECT DISTINCT ?id WHERE {{ \
         ?w <http://www.w3.org/2002/07/owl#sameAs> <http://publications.europa.eu/resource/celex/3{}> . \
         ?c cdm:act_consolidated_based_on_resource_legal ?w ; cdm:resource_legal_id_celex ?id . \
         }} ORDER BY DESC(?id) LIMIT 1",
        law.act()
    );
    let mut response = client()
        .get(format!("{OFFICE}/webapi/rdf/sparql"))
        .query("query", query)
        .query("format", "application/sparql-results+json")
        .call()
        .map_err(io::Error::other)?;
    if response.status() != 200 {
        return Err(io::Error::other(
            "EU consolidation search did not return a result.",
        ));
    }
    let bytes = response
        .body_mut()
        .with_config()
        .limit(64 * 1024)
        .read_to_vec()
        .map_err(io::Error::other)?;
    latest(law, &bytes)
}

// The Office returns an HTTP identifier for the archive. Rebuild the one
// expected path over HTTPS. Never follow a server-supplied URL directly.
fn archive_url(location: &str) -> io::Result<String> {
    let id = location
        .strip_prefix("http://")
        .or_else(|| location.strip_prefix("https://"))
        .and_then(|s| s.strip_prefix("publications.europa.eu/resource/cellar/"))
        .and_then(|s| s.strip_suffix("/zip"))
        .filter(|s| {
            !s.is_empty()
                && s.len() <= 80
                && !s.contains("..")
                && s.bytes()
                    .all(|c| c.is_ascii_hexdigit() || matches!(c, b'.' | b'-'))
        })
        .ok_or_else(|| io::Error::other("Unexpected location for the EU XML archive."))?;
    Ok(format!("{OFFICE}/resource/cellar/{id}/zip"))
}

pub(super) fn fetch(law: &Law, celex: &str) -> io::Result<Vec<u8>> {
    let agent = client();
    let response = agent
        .get(format!("{OFFICE}/resource/celex/{celex}.ENG"))
        .header("Accept", "application/zip;mtype=fmx4")
        .call()
        .map_err(io::Error::other)?;
    let location = response
        .headers()
        .get("location")
        .and_then(|s| s.to_str().ok());
    if response.status() != 303 {
        return Err(io::Error::other(
            "Could not locate the English FORMEX archive.",
        ));
    }
    download(law, &agent, &archive_url(location.unwrap_or_default())?)
}

pub(super) fn pinned(law: &Law) -> io::Result<Vec<u8>> {
    download(law, &client(), law.archive())
}

fn download(law: &Law, agent: &Agent, url: &str) -> io::Result<Vec<u8>> {
    let mut response = agent.get(url).call().map_err(io::Error::other)?;
    if response.status() != 200 {
        return Err(io::Error::other("EU archive download failed."));
    }
    extract(law, &read_xml(response.body_mut().as_reader())?)
}

fn extract(law: &Law, bytes: &[u8]) -> io::Result<Vec<u8>> {
    let mut zip = ZipArchive::new(Cursor::new(bytes))?;
    let prefix = format!("CL{}EN", law.act());
    let mut found = None;
    for i in 0..zip.len() {
        let file = zip.by_index(i)?;
        if let Some(seq) = file
            .name()?
            .strip_prefix(&prefix)
            .and_then(|s| s.strip_suffix(".0001.xml"))
            && seq.len() == 7
            && seq.bytes().all(|b| b.is_ascii_digit())
        {
            if found.is_some() {
                return Err(io::Error::other("Ambiguous FORMEX archive."));
            }
            found = Some(read_xml(file)?);
        }
    }
    found.ok_or_else(|| io::Error::other("Missing English consolidated XML in EU archive."))
}

#[cfg(test)]
mod tests {
    use super::super::find;
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    #[test]
    fn latest_requires_the_correct_act_and_a_valid_fresh_date() {
        let law = find("eu-cra").unwrap();
        let search = |id| {
            let reply = serde_json::json!({"results":{"bindings":[{"id":{"value":id}}]}});
            latest(law, reply.to_string().as_bytes())
        };
        assert_eq!(search(law.celex()).unwrap(), law.celex());
        assert_eq!(
            search("02024R2847-20270201").unwrap(),
            "02024R2847-20270201"
        );
        for bad in [
            "02024R2847-20270229",
            "02024R2847-20240101",
            "02024R1689-20260727",
            "bad",
        ] {
            assert!(search(bad).is_err());
        }
        assert!(latest(law, br#"{"results":{"bindings":[]}}"#).is_err());
    }

    #[test]
    fn never_follow_untrusted_redirects() {
        let law = find("eu-cra").unwrap();
        let legacy = law.archive().replacen("https:", "http:", 1);
        assert_eq!(archive_url(&legacy).unwrap(), law.archive());
        for bad in [
            "https://example.org/resource/cellar/abc/zip",
            "https://publications.europa.eu/resource/cellar/../zip",
            "http://publications.europa.eu/resource/cellar/abc/other/zip",
            "file:///zip",
        ] {
            assert!(archive_url(bad).is_err());
        }
    }

    #[test]
    fn accept_only_a_single_matching_english_document_in_memory() {
        let law = find("eu-cra").unwrap();
        let unpack = |names: &[&str]| {
            let mut writer = zip::ZipWriter::new(Cursor::new(vec![]));
            for name in names {
                writer
                    .start_file(*name, SimpleFileOptions::default())
                    .unwrap();
                writer.write_all(name.as_bytes()).unwrap();
            }
            extract(law, &writer.finish().unwrap().into_inner())
        };
        let main = "CL2024R2847EN0000030.0001.xml";
        let descriptor = "CL2024R2847EN0000030.0001.doc.xml";
        assert_eq!(unpack(&[descriptor, main]).unwrap(), main.as_bytes());
        assert!(unpack(&[main, "CL2024R2847EN0000040.0001.xml"]).is_err());
        assert!(
            unpack(&[
                descriptor,
                "CL2024R2847DA0000030.0001.xml",
                "CL2016R0679EN0000020.0001.xml"
            ])
            .is_err()
        );
    }
}
