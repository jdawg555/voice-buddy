use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    #[default]
    General,
    Asc,
    VetSpecialty,
    FunctionalMedicine,
}

pub const ASC_LEXICON: &str = "eClinicalWorks, Athenahealth, Cerner, Waystar, Qgenda, Availity, Optum, HST, AdvantX, Vision, Amkai, SIS, Provation, UnitedHealthcare, UHC, Aetna, Cigna, Humana, BlueCross BlueShield, BCBS Tennessee, Anthem, Medicare, Medicaid, TennCare, Medtronic, Stryker, Arthrex, DePuy Synthes, Zimmer Biomet, Smith and Nephew, NuVasive, Globus, Olympus, Boston Scientific, propofol, sevoflurane, fentanyl, midazolam, rocuronium, dexmedetomidine, lidocaine, bupivacaine, ondansetron, ketorolac, colonoscopy, polypectomy, EGD, septoplasty, turbinate reduction, tonsillectomy, adenoidectomy, myringotomy, tympanostomy, cholecystectomy, hernia repair, inguinal, umbilical, hemorrhoidectomy, hysteroscopy, dilation and curettage, LEEP, laparoscopy, arthroscopy, rotator cuff repair, ACL reconstruction, meniscectomy, carpal tunnel release, trigger finger release, lumbar laminectomy, microdiscectomy, epidural steroid injection, facet joint injection, medial branch block, radiofrequency ablation, prior authorization, precertification, preauthorization, peer to peer, medical necessity, reconsideration, CARC, RARC, remittance advice, explanation of benefits, clearinghouse, claim scrubber, modifier, bilateral, distinct procedural service, NCCI edit, place of service, implant log, unique device identifier, operative report, anesthesia record, history and physical, ASA classification, monitored anesthesia care, CRNA, block time, case cart, preference card, charge capture, encounter, superbill, ICD-10, HCPCS, CPT, HIPAA, BAA, referral, referring provider";

pub const VET_SPECIALTY_LEXICON: &str = "ezyVet, Cornerstone, AVImark, Vetspire, Provet Cloud, Instinct, ImproMed, IDEXX Neo, Hippo Manager, DaySmart Vet, Trupanion, Nationwide, Embrace, Healthy Paws, MetLife Pet, Pets Best, Figo, ASPCA Pet Insurance, Lemonade Pet, VetDirect Pay, ACVS, DACVS, DACVAA, DACVIM, DACVR, DACVECC, Diplomate, board certified, MedVet, BluePearl, VCA, Ethos, Mars Veterinary, NVA, Pathway, AmeriVet, TPLO, tibial plateau leveling osteotomy, TTA, tibial tuberosity advancement, lateral suture, femoral head ostectomy, total hip replacement, hemilaminectomy, ventral slot, dorsal laminectomy, atlantoaxial stabilization, splenectomy, gastropexy, gastric dilatation volvulus, enterotomy, enterectomy, cystotomy, perineal urethrostomy, mass removal, soft tissue sarcoma, mast cell tumor, hemangiosarcoma, osteosarcoma, amputation, limb sparing, brachycephalic airway, soft palate resection, laryngeal tieback, cherry eye, entropion, enucleation, medetomidine, dexmedetomidine, butorphanol, hydromorphone, methadone, buprenorphine, ketamine, propofol, alfaxalone, isoflurane, sevoflurane, atipamezole, maropitant, Cerenia, gabapentin, pregabalin, trazodone, carprofen, meloxicam, Onsior, Galliprant, cefazolin, cefovecin, pradofloxacin, enrofloxacin, Convenia, vincristine, doxorubicin, CHOP protocol, chemotherapy, lymphoma, canine, feline, equine, locoregional epidural, fluoroscopy, arthroscopy, ovariohysterectomy, histopathology, cytology, preauthorization, pet insurance claim, deductible, reimbursement";

pub const FUNCTIONAL_MEDICINE_LEXICON: &str = "Charm EHR, ChARM, QuickBooks, Bridge, iFax, LabCorp, Quest Diagnostics, Google Sheets, Xymogen, Thorne, Designs for Health, Pure Encapsulations, Metagenics, Ortho Molecular, Fullscript, Wellevate, DUTCH test, DUTCH Complete, GI MAP, GI Effects, NutrEval, MRT, OAT, organic acids test, Spectracell, IgG food sensitivity, Cyrex, Genova, Doctors Data, Diagnostic Solutions, Mosaic Diagnostics, ZRT, Dunwoody, Boston Heart, micronutrient panel, hormone panel, cortisol, DHEA, estradiol, progesterone, testosterone, free T3, free T4, reverse T3, TSH, TPO, thyroglobulin antibodies, fasting insulin, HOMA IR, hemoglobin A1c, homocysteine, MMA, methylmalonic acid, vitamin D, ferritin, omega 3 index, hs CRP, NAC, N acetylcysteine, magnesium glycinate, magnesium threonate, methylated B complex, methylfolate, methylcobalamin, lithium orotate, berberine, curcumin, quercetin, resveratrol, ashwagandha, rhodiola, L theanine, melatonin, glutathione, CoQ10, ubiquinol, omega 3, fish oil, vitamin D3 K2, zinc picolinate, selenium, iodine, inositol, GABA, 5 HTP, SIBO, IBS, leaky gut, intestinal permeability, MTHFR, COMT, Hashimoto's, Graves, hypothyroid, adrenal fatigue, HPA axis dysfunction, dysautonomia, POTS, mast cell activation, MCAS, PANS, PANDAS, mold toxicity, mycotoxin, Lyme, chronic fatigue, fibromyalgia, perimenopause, andropause, cash pay, superbill, out of network, HSA, FSA, concierge, membership, telehealth, supplement protocol, refill, mail order";

pub const GENERAL_LEXICON: &str = "patient, provider, clinician, encounter, chart, intake, referral, MRN, DOB, SOAP note, assessment and plan, chief complaint, history of present illness, review of systems, vital signs, blood pressure, heart rate, BMI, allergy, PRN, intravenous, intramuscular, subcutaneous, milligram, microgram, milliliter, anterior, posterior, lateral, medial, proximal, distal, bilateral, ipsilateral, contralateral, ICD-10, CPT, HCPCS, prior authorization, preauthorization, copay, deductible, HIPAA, BAA, telehealth, statin, antibiotic, opioid, anesthesia";

pub fn lexicon_for(channel: Channel) -> &'static str {
    match channel {
        Channel::General => GENERAL_LEXICON,
        Channel::Asc => ASC_LEXICON,
        Channel::VetSpecialty => VET_SPECIALTY_LEXICON,
        Channel::FunctionalMedicine => FUNCTIONAL_MEDICINE_LEXICON,
    }
}

/// Whisper's initial_prompt budget. Keep this tight — stuffing a giant
/// healthcare lexicon here makes Whisper invent those terms as "random
/// words" on short/noisy audio (classic prompt hallucination).
const MAX_PROMPT_CHARS: usize = 400;

/// Merge user custom words + personal dictionary, de-duplicated
/// case-insensitively, preserving first-seen casing/order.
pub fn merge_user_dictionary(
    custom_words: &[String],
    personal_dictionary: &[String],
) -> Vec<String> {
    let mut ordered: Vec<String> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();

    for term in custom_words.iter().chain(personal_dictionary.iter()) {
        let trimmed = term.trim();
        if trimmed.is_empty() {
            continue;
        }
        let key = trimmed.to_lowercase();
        if seen.insert(key) {
            ordered.push(trimmed.to_string());
        }
    }

    ordered
}

fn push_term(
    term: &str,
    ordered: &mut Vec<String>,
    seen: &mut std::collections::HashSet<String>,
) {
    let trimmed = term.trim();
    if trimmed.is_empty() {
        return;
    }
    let key = trimmed.to_lowercase();
    if seen.insert(key) {
        ordered.push(trimmed.to_string());
    }
}

fn join_capped(ordered: &[String], max_chars: usize) -> Option<String> {
    let mut out = String::new();
    for term in ordered {
        let candidate_len = out.len() + if out.is_empty() { 0 } else { 2 } + term.len();
        if candidate_len > max_chars {
            break;
        }
        if !out.is_empty() {
            out.push_str(", ");
        }
        out.push_str(term);
    }

    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

/// Build Whisper's `initial_prompt` from the user's dictionary only.
///
/// Channel healthcare lexicons are intentionally NOT included: dumping
/// ~180 medical terms into the prompt causes Whisper to hallucinate
/// those words into unrelated dictation. User terms still get bias +
/// post-hoc fuzzy correction on every engine.
pub fn build_initial_prompt(
    _channel: Channel,
    custom_words: &[String],
    personal_dictionary: &[String],
) -> Option<String> {
    let ordered = merge_user_dictionary(custom_words, personal_dictionary);
    join_capped(&ordered, MAX_PROMPT_CHARS)
}

/// Explicit opt-in for channel lexicon bias (tests + future setting).
/// Prefer `build_initial_prompt` for production transcription.
pub fn build_initial_prompt_with_channel_lexicon(
    channel: Channel,
    custom_words: &[String],
    personal_dictionary: &[String],
) -> Option<String> {
    let mut ordered: Vec<String> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();

    for w in custom_words {
        push_term(w, &mut ordered, &mut seen);
    }
    for w in personal_dictionary {
        push_term(w, &mut ordered, &mut seen);
    }
    for w in lexicon_for(channel).split(',') {
        push_term(w, &mut ordered, &mut seen);
    }

    join_capped(&ordered, MAX_PROMPT_CHARS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_channel_is_general() {
        assert_eq!(Channel::default(), Channel::General);
    }

    #[test]
    fn empty_user_dictionary_yields_no_prompt() {
        // No user terms → no initial_prompt. Channel lexicon must not
        // sneak in and invent medical words on silence.
        assert!(build_initial_prompt(Channel::General, &[], &[]).is_none());
    }

    #[test]
    fn user_dictionary_builds_prompt_without_lexicon() {
        let p = build_initial_prompt(
            Channel::General,
            &["Fullscript".to_string()],
            &["Dr Pratt".to_string()],
        )
        .unwrap();
        assert!(p.contains("Fullscript"));
        assert!(p.contains("Dr Pratt"));
        assert!(
            !p.contains("MRN"),
            "channel lexicon must not appear in default prompt"
        );
    }

    #[test]
    fn ismp_flagged_abbreviations_are_not_in_lexicons() {
        // q.d., q.i.d., BID, TID, QID, NPO, NKDA — biasing whisper toward
        // these is a patient-safety smell (ISMP error-prone list). They
        // belong in custom_words / personal_dictionary if a tenant
        // specifically wants them, NOT in our shipped baseline.
        for danger in &["q.d.", "q.i.d.", "BID", "TID", "QID", "NKDA"] {
            assert!(
                !ASC_LEXICON.contains(danger),
                "ASC_LEXICON must not include ISMP-flagged abbreviation {danger:?}"
            );
            assert!(
                !GENERAL_LEXICON.contains(danger),
                "GENERAL_LEXICON must not include ISMP-flagged abbreviation {danger:?}"
            );
        }
    }

    #[test]
    fn custom_words_come_first_when_lexicon_enabled() {
        let p = build_initial_prompt_with_channel_lexicon(
            Channel::Asc,
            &["Dr Ngozi".to_string()],
            &[],
        )
        .unwrap();
        let dr = p.find("Dr Ngozi").expect("custom word present");
        let lex = p.find("eClinicalWorks").expect("lexicon present");
        assert!(dr < lex, "custom words must precede lexicon");
    }

    #[test]
    fn dedup_is_case_insensitive() {
        let p = build_initial_prompt(
            Channel::General,
            &["bid".to_string(), "Mrn".to_string()],
            &["BID".to_string()],
        )
        .unwrap();
        let lowered = p.to_lowercase();
        assert_eq!(lowered.matches("bid").count(), 1);
        assert_eq!(lowered.matches("mrn").count(), 1);
    }

    #[test]
    fn length_cap_does_not_truncate_mid_word() {
        let many: Vec<String> = (0..80).map(|i| format!("TermNumber{i}")).collect();
        let p = build_initial_prompt(Channel::Asc, &many, &[]).unwrap();
        assert!(p.len() <= MAX_PROMPT_CHARS);
        assert!(!p.ends_with(','));
        assert!(!p.ends_with(' '));
        let last = p.rsplit(", ").next().unwrap();
        assert!(!last.is_empty());
        assert!(many.iter().any(|t| t == last));
    }

    #[test]
    fn opt_in_lexicon_still_includes_general_baseline() {
        let p = build_initial_prompt_with_channel_lexicon(Channel::General, &[], &[]).unwrap();
        assert!(p.contains("MRN"));
        assert!(p.contains("SOAP"));
    }

    #[test]
    fn vet_lexicon_includes_tplo() {
        let p = build_initial_prompt_with_channel_lexicon(Channel::VetSpecialty, &[], &[]).unwrap();
        assert!(p.contains("TPLO"));
    }

    #[test]
    fn fm_lexicon_includes_dutch() {
        let p =
            build_initial_prompt_with_channel_lexicon(Channel::FunctionalMedicine, &[], &[]).unwrap();
        assert!(p.contains("DUTCH"));
    }

    #[test]
    fn personal_dictionary_comes_after_custom_words_before_lexicon() {
        let p = build_initial_prompt_with_channel_lexicon(
            Channel::Asc,
            &["UserCustom".to_string()],
            &["TenantTerm".to_string()],
        )
        .unwrap();
        let uc = p.find("UserCustom").expect("custom word present");
        let tt = p.find("TenantTerm").expect("dict term present");
        let lex = p.find("eClinicalWorks").expect("lexicon present");
        assert!(uc < tt, "custom_words must precede personal_dictionary");
        assert!(tt < lex, "personal_dictionary must precede channel lexicon");
    }

    #[test]
    fn personal_dictionary_dedups_against_custom_words_and_lexicon() {
        let p = build_initial_prompt_with_channel_lexicon(
            Channel::Asc,
            &["Waystar".to_string()],
            &["waystar".to_string(), "Dr Ngozi".to_string()],
        )
        .unwrap();
        assert_eq!(p.to_lowercase().matches("waystar").count(), 1);
        assert!(p.contains("Dr Ngozi"));
    }

    #[test]
    fn merge_user_dictionary_preserves_order_and_dedups() {
        let merged = merge_user_dictionary(
            &["Fullscript".to_string(), "berberine".to_string()],
            &["Berberine".to_string(), "Dr Pratt".to_string()],
        );
        assert_eq!(
            merged,
            vec![
                "Fullscript".to_string(),
                "berberine".to_string(),
                "Dr Pratt".to_string()
            ]
        );
    }
}
