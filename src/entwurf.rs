//! Lokale, an Projekt und Revisionsprüfwert gebundene Facharbeit.
use crate::{
    fach::Fach,
    plan::{Bezug, Plan},
    profil,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};
const LIMIT: u64 = 512 * 1024;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(deny_unknown_fields)]
pub struct Stand {
    pub fach: Fach,
    pub notiz: String,
    pub markierung: Option<String>,
    pub vorschlag: Option<String>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Datei {
    format: String,
    modul: String,
    quelle: Bezug,
    entwurf: Stand,
}
fn pruefen(p: &Plan, s: &Stand) -> Result<(), String> {
    if s.notiz.len() > 60_000 || s.vorschlag.as_ref().is_some_and(|s| s.len() > 60_000) {
        return Err("Der Text umfasst mehr als 60.000 Bytes.".into());
    }
    if s.markierung.as_ref().is_some_and(|k| p.index(k).is_none()) {
        return Err("Die Objektkennung fehlt im geladenen Modell.".into());
    }
    s.fach.aktuell(p)?;
    Ok(())
}
pub fn lesen(path: &Path, p: &Plan) -> Result<Stand, String> {
    let f = fs::File::open(path).map_err(|e| e.to_string())?;
    if !f.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("Bitte eine reguläre Datei wählen.".into());
    }
    let mut b = Vec::new();
    f.take(LIMIT + 1)
        .read_to_end(&mut b)
        .map_err(|e| e.to_string())?;
    if b.len() as u64 > LIMIT {
        return Err("Der Fachentwurf ist größer als 512 KiB.".into());
    }
    let raw: serde_json::Value = serde_json::from_slice(&b).map_err(|e| e.to_string())?;
    if raw.get("schemaVersion").is_some() || raw.get("request").is_some() {
        let q = crate::fach::paket(p)?;
        let r = if raw.get("request").is_some() {
            if raw.get("expected").is_some() {
                if !p.bezug.beispiel
                    || raw
                        != serde_json::from_str::<serde_json::Value>(include_str!(
                            "../beispiele/uebergabe.json"
                        ))
                        .unwrap()
                {
                    return Err("Nur das P27-Beispiel darf eine Testhülle verwenden.".into());
                }
            } else if serde_json::from_slice::<crate::fach::Quelle>(&b)
                .map_err(|e| e.to_string())?
                != q
            {
                return Err("Das Paket entspricht nicht dem aktuellen Quellstand.".into());
            }
            &raw["request"]
        } else {
            &raw
        };
        if r != &serde_json::to_value(&q.request).unwrap() {
            return Err("Auftrag weicht vom aktuellen PLAN-/STRUCT-Paket ab.".into());
        }
        let stand = Stand {
            markierung: Some(q.plan.member_id.clone()),
            fach: Fach::neu(q),
            ..Default::default()
        };
        pruefen(p, &stand)?;
        return Ok(stand);
    }
    if raw.pointer("/entwurf/fach/teilung").is_some() {
        return Err(
            "Früherer Teilungsversuch ohne Trägerbezug. Bitte den Fachauftrag neu öffnen.".into(),
        );
    }
    let data: Datei = serde_json::from_slice(&b)
        .map_err(|_| format!("Kein gültiger {}-Entwurf.", profil::NAME))?;
    if data.format != "kionov.fach/1" || data.modul != profil::ID {
        return Err("Der Entwurf gehört zu einer anderen Anwendung oder Formatversion.".into());
    }
    if p.bezug != data.quelle {
        return Err(
            "Projekt oder Revision weichen ab. Öffne zuerst den zugehörigen PLAN-Stand.".into(),
        );
    }
    pruefen(p, &data.entwurf)?;
    Ok(data.entwurf)
}
pub fn speichern(path: &Path, p: &Plan, s: &Stand) -> Result<(), String> {
    if !path
        .extension()
        .is_some_and(|s| s.eq_ignore_ascii_case("json"))
    {
        return Err("Bitte einen neuen Dateinamen mit der Endung .json verwenden.".into());
    }
    pruefen(p, s)?;
    let data = Datei {
        format: "kionov.fach/1".into(),
        modul: profil::ID.into(),
        quelle: p.bezug.clone(),
        entwurf: s.clone(),
    };
    let b = serde_json::to_vec_pretty(&data).map_err(|e| e.to_string())?;
    if b.len() as u64 > LIMIT {
        return Err("Der Entwurf ist zu groß.".into());
    }
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("Bitte einen neuen Namen wählen. {e}"))?;
    let result = f.write_all(&b).and_then(|_| f.sync_all());
    drop(f);
    result.map_err(|e| {
        format!("Speichern fehlgeschlagen. Die neue Datei kann unvollständig sein. {e}")
    })?;
    if &lesen(path, p)? != s {
        return Err("Beim Wiederlesen ist eine Abweichung aufgefallen.".into());
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn getrennte_entwuerfe() {
        let mut p = Plan::beispiel();
        let file = std::env::temp_dir().join(format!(
            "{}-{}-{:?}.json",
            profil::ID,
            std::process::id(),
            std::thread::current().id()
        ));
        let mut s = Stand {
            notiz: "Außenwand – Handnotiz".into(),
            markierung: Some("UZ-04".into()),
            ..Default::default()
        };
        s.fach = Fach::beispiel();
        s.fach.feld.as_mut().unwrap().anwenden().unwrap();
        speichern(&file, &p, &s).unwrap();
        assert_eq!(lesen(&file, &p).unwrap(), s);
        assert!(speichern(&file, &p, &Stand::default()).is_err());
        let mut bad = s.clone();
        bad.markierung = Some("fehlt".into());
        assert!(pruefen(&p, &bad).is_err());
        p.bezug.revision = "P28".into();
        assert!(lesen(&file, &p).is_err());
        fs::remove_file(file).unwrap()
    }
}

pub fn rueckgabe(ordner: &Path, p: &Plan, s: &Stand) -> Result<std::path::PathBuf, String> {
    use sha2::{Digest, Sha256};
    pruefen(p, s)?;
    let feld = s.fach.feld.as_ref().ok_or("Kein Feld ausgewählt.")?;
    let result = feld.auszug()?;
    let key = Sha256::digest(feld.quelle.request.operation_id.as_bytes());
    let path = ordner.join(format!("rebar-{key:x}.json"));
    let bytes = serde_json::to_vec_pretty(&result).map_err(|e| e.to_string())?;
    match fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&path)
    {
        Ok(mut f) => f
            .write_all(&bytes)
            .and_then(|_| f.sync_all())
            .map_err(|e| e.to_string())?,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e.to_string()),
    }
    let mut existing = Vec::new();
    fs::File::open(&path)
        .map_err(|e| e.to_string())?
        .take(bytes.len() as u64 + 1)
        .read_to_end(&mut existing)
        .map_err(|e| e.to_string())?;
    if existing != bytes {
        return Err(
            "Andere Rückgabe zur gleichen Vorgangskennung. Neuen PLAN-Auftrag anfordern.".into(),
        );
    }
    Ok(path)
}
