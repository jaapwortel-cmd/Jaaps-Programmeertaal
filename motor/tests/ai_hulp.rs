//! Proeven voor de AI-hulp. De gewone proeven hebben geen model nodig. De echte proef met gpt-oss draait alleen
//! met `cargo test -- --ignored` op een computer waar het model staat (zie ai_hulp::plekken).

use motor::ai_hulp::{self, Antwoord, Uitkomst};

#[test]
fn zinnen_uit_een_antwoord_halen() {
    let a = "```\n- Maak een venster met als titel Rekenen\n2. Maak een knop met als naam Tel op\n`Toon \"klaar\"`\n\"Wacht 2 seconden\"\n```";
    assert_eq!(
        ai_hulp::haal_regels(a),
        vec!["Maak een venster met als titel Rekenen", "Maak een knop met als naam Tel op", "Toon \"klaar\"", "Wacht 2 seconden"]
    );
}

#[test]
fn kan_niet_herkennen() {
    assert_eq!(ai_hulp::lees_antwoord("KAN NIET: de taal heeft geen 3D-beeld."), Antwoord::KanNiet("de taal heeft geen 3D-beeld.".into()));
    assert!(matches!(ai_hulp::lees_antwoord("Maak een venster met als titel Hallo"), Antwoord::Regels(_)));
}

#[test]
fn goede_en_foute_zinnen_controleren() {
    let goed = vec!["Maak een venster met als titel Hallo".to_string(), "Maak een knop met als naam Welkom".to_string()];
    assert!(ai_hulp::controleer("", &goed).is_empty(), "{:?}", ai_hulp::controleer("", &goed));
    let fout = vec!["Teken een draak in 3D op het scherm".to_string()];
    assert!(!ai_hulp::controleer("", &fout).is_empty());
    assert!(!ai_hulp::controleer("", &[]).is_empty());
}

#[test]
fn json_heen_en_terug() {
    let t = "Regel één\n\"aanhaling\" en \\ schuine streep";
    let j = format!("{{\"choices\":[{{\"message\":{{\"role\":\"assistant\",\"content\":{}}}}}]}}", ai_hulp::json_tekst(t));
    assert_eq!(ai_hulp::json_veld(&j, "\"message\"", "content").as_deref(), Some(t));
    assert_eq!(ai_hulp::json_veld("{\"content\":\"\\u00e9\\ud83d\\ude00\"}", "", "content").as_deref(), Some("é😀"));
}

#[test]
fn zinnenlijst_staat_erin() {
    let l = ai_hulp::zinnenlijst();
    assert!(l.contains("Maak een venster"), "De lijst met zinnen uit de README ontbreekt.");
    assert!(!l.contains("## 6."));
}

/// De echte proef: gpt-oss maakt van een wens zinnen die de taal goedkeurt.
#[test]
#[ignore]
fn echte_ai_hulp() {
    let Some(b) = ai_hulp::zoek_bestanden() else {
        panic!("Het model staat niet op deze computer.");
    };
    let start = std::time::Instant::now();
    let u = ai_hulp::vraag(&b, "Maak een venster met een knop Hallo. Als ik op de knop druk, toon dan de tekst Goedendag.", "");
    println!("Duur: {} seconden", start.elapsed().as_secs());
    println!("{:?}", u);
    // Een tweede vraag: de motor draait al en kent de vaste uitleg al, dus dat gaat sneller.
    let start2 = std::time::Instant::now();
    let u2 = ai_hulp::vraag(&b, "Zet er een tekstvak Naam bij.", "Maak een venster met als titel Hallo");
    println!("Tweede vraag: {} seconden: {:?}", start2.elapsed().as_secs(), u2);
    ai_hulp::stop_motor();
    match u {
        Ok(Uitkomst::Regels(r)) => assert!(ai_hulp::controleer("", &r).is_empty()),
        anders => panic!("Geen goede zinnen: {:?}", anders),
    }
}
