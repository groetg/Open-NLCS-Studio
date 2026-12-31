//! De versies van de NLCS naast elkaar. Alles wat in de tabellen opzoekt
//! (`snapshot`, `object_tree`, `hoofdgroep_codes`, ...) kijkt naar de actieve
//! versie. Dat is [`TEKENVERSIE`], behalve binnen [`met_versie`].
//!
//! Een versie erbij: zet de tabellen in `data/`, en voeg een regel toe in
//! `build.rs` en in [`VERSIES`].

use super::*;
use ocs_plugin_api::host::XRecordEntry;
use std::cell::Cell;

pub(super) struct Versie {
    /// Zo staat de keuze in de tekening. Niet wijzigen.
    pub(super) sleutel: &'static str,
    pub(super) naam: &'static str,
    /// De tag van nl-digigo/NLCS waar de tabellen van zijn.
    pub(super) uitgave: &'static str,
    pub(super) json: &'static str,
}

pub(super) static VERSIES: [Versie; 2] = [
    Versie {
        sleutel: "5.0.2",
        naam: "NLCS 5.0.2",
        uitgave: "v5.02def-clean",
        json: include_str!(concat!(env!("OUT_DIR"), "/nlcs_snapshot_5.0.2.json")),
    },
    Versie {
        sleutel: "5.2",
        naam: NLCS_DATA_VERSIE,
        uitgave: "5.2.2-acceptance",
        json: include_str!(concat!(env!("OUT_DIR"), "/nlcs_snapshot_5.2.json")),
    },
];

/// Hiermee tekent de plugin. De symbolen op deze computer horen er ook bij.
pub(super) const TEKENVERSIE: usize = 1;

const WOORDENBOEK: [&str; 1] = ["OPEN_NLCS_STUDIO"];
const RECORD: &str = "NLCS_VERSIE";

thread_local! {
    static ACTIEF: Cell<usize> = const { Cell::new(TEKENVERSIE) };
}

pub(super) fn actief() -> usize {
    ACTIEF.get()
}

/// Voert `doe` uit met `versie` als actieve versie, op deze thread.
pub(super) fn met_versie<T>(versie: usize, doe: impl FnOnce() -> T) -> T {
    /// Zet de vorige versie ook terug als `doe` afbreekt.
    struct Terug(usize);
    impl Drop for Terug {
        fn drop(&mut self) {
            ACTIEF.set(self.0);
        }
    }
    let _terug = Terug(ACTIEF.replace(versie));
    doe()
}

/// Iets dat per versie een keer wordt opgebouwd.
pub(super) struct PerVersie<T>([OnceLock<T>; VERSIES.len()]);

impl<T> PerVersie<T> {
    pub(super) const fn new() -> Self {
        Self([const { OnceLock::new() }; VERSIES.len()])
    }

    pub(super) fn get_or_init(&self, bouw: impl FnOnce() -> T) -> &T {
        self.0[actief()].get_or_init(bouw)
    }

    #[cfg(test)]
    pub(super) fn get(&self) -> Option<&T> {
        self.0[actief()].get()
    }
}

/// De versie die in de tekening is vastgelegd.
pub(super) fn van_tekening(host: &dyn HostApi) -> Option<usize> {
    let record = host.read_xrecord(&WOORDENBOEK, RECORD).ok()?;
    let sleutel = record.first()?.value.as_string()?;
    VERSIES.iter().position(|versie| versie.sleutel == sleutel)
}

pub(super) fn bewaar_in_tekening(host: &mut dyn HostApi, versie: usize) -> Result<(), String> {
    let record = vec![XRecordEntry::string(1, VERSIES[versie].sleutel)];
    match host.read_xrecord(&WOORDENBOEK, RECORD) {
        Ok(_) => host.update_xrecord(&WOORDENBOEK, RECORD, record),
        Err(_) => host.create_xrecord(&WOORDENBOEK, RECORD, record),
    }
    .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elke_versie_heeft_zijn_eigen_tabellen() {
        let kleur = || {
            let mut bomen = object_tree().iter();
            let fietspad =
                bomen.find(|o| o.hoofdgroep == "AM" && o.omschrijving == "AS_PAD_FIETSPAD_RECHT");
            fietspad.unwrap().eigenschappen.bestaand.kleur
        };
        let tel = || (snapshot().objecten.len(), snapshot().symbolen.len());
        assert_eq!(kleur(), 40);
        assert_eq!(tel().0, 4602);
        met_versie(0, || {
            assert_eq!(kleur(), 50);
            let (objecten, symbolen) = tel();
            assert!(objecten > 3691, "{objecten}");
            assert_eq!(symbolen, 3572);
            // De tabel van WH heeft puntkomma's en komma's door elkaar.
            // Voor HC (houtconstructies) heeft 5.0.2 geen tabel.
            for hoofdgroep in hoofdgroep_codes().iter().filter(|c| *c != "HC") {
                let vol = |o: &&nlcs_core::object::NlcsObject| o.hoofdgroep == *hoofdgroep;
                assert!(snapshot().objecten.iter().any(|o| vol(&o)), "{hoofdgroep}");
            }
            let geldig = |o: &nlcs_core::object::NlcsObject| o.hoofdgroep.len() == 2;
            assert!(snapshot().objecten.iter().all(geldig));
        });
        assert_eq!(actief(), TEKENVERSIE);
        assert_eq!(kleur(), 40);
    }

    #[test]
    fn de_uitgave_hoort_bij_de_submodule() {
        let map = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/nlcs");
        let uit = std::process::Command::new("git")
            .args(["-C", map, "tag", "--points-at", "HEAD"])
            .output();
        let tags = uit.map_or(String::new(), |uit| {
            String::from_utf8_lossy(&uit.stdout).into_owned()
        });
        // Zonder git of tags valt er niets te vergelijken.
        let mut tags = tags.lines().peekable();
        if tags.peek().is_some() {
            assert!(tags.any(|tag| tag == VERSIES[TEKENVERSIE].uitgave));
        }
    }
}
