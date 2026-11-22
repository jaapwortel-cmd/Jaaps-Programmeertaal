//! AI-hulp (Jaap, 22 nov 2026: "doe maar die GPT Oss"): een taalmodel op je EIGEN computer (gpt-oss 20B met
//! llama.cpp) schrijft een wens om naar zinnen van Jaap's Programmeertaal. Het is een extra: alles in de taal werkt
//! ook zonder. De regels blijven:
//! - Geen internet: alleen een verbinding met de motor op deze computer (127.0.0.1).
//! - Niet gokken: elke voorgestelde zin wordt eerst door de taal zelf gecontroleerd (crate::lees). Klopt er iets
//!   niet, dan krijgt het model de fout één keer terug; klopt het daarna nog niet, dan zegt het programma dat eerlijk.
//! - Pas na "ja" komt er iets in je programma (dat doet de editor).
//! Dit is het enige bestand waarin een taalmodel wordt gebruikt (motor/tests/geen_ai.rs controleert dat).

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Het model dat Jaap koos: gpt-oss 20B (gemeten op zijn laptop: ongeveer 7,6 tokens per seconde).
pub const MODEL_BESTAND: &str = "gpt-oss-20b-MXFP4.gguf";
const POORT: u16 = 51543;

/// Wat de AI-hulp nodig heeft: de motor (llama-server.exe) en het model.
#[derive(Debug, Clone, PartialEq)]
pub struct Bestanden {
    pub motor: PathBuf,
    pub model: PathBuf,
}

/// Waar de AI-hulp de motor en het model zoekt, op volgorde:
/// 1. %LOCALAPPDATA%\Jaaps Programmeertaal\AI-hulp (llama-server.exe en het model, of een map modellen);
/// 2. %USERPROFILE%\LokaleAI (llama-cpu\llama-server.exe en modellen\, zoals op Jaaps computers).
pub fn plekken() -> Vec<(PathBuf, PathBuf)> {
    let mut v = Vec::new();
    if let Some(l) = std::env::var_os("LOCALAPPDATA") {
        let m = PathBuf::from(l).join("Jaaps Programmeertaal").join("AI-hulp");
        v.push((m.join("llama-server.exe"), m.join(MODEL_BESTAND)));
        v.push((m.join("motor").join("llama-server.exe"), m.join("modellen").join(MODEL_BESTAND)));
    }
    if let Some(u) = std::env::var_os("USERPROFILE") {
        let m = PathBuf::from(u).join("LokaleAI");
        v.push((m.join("llama-cpu").join("llama-server.exe"), m.join("modellen").join(MODEL_BESTAND)));
    }
    v
}

pub fn zoek_bestanden() -> Option<Bestanden> {
    plekken().into_iter().find(|(e, m)| e.is_file() && m.is_file()).map(|(motor, model)| Bestanden { motor, model })
}

// ---------------------------------------------------------------- de vraag aan het model

/// De lijst met zinnen die werken (hoofdstuk 5 van de README), zodat het model alleen echte zinnen gebruikt.
pub fn zinnenlijst() -> &'static str {
    const README: &str = include_str!("../../README.md");
    let begin = README.find("## 5.").unwrap_or(0);
    let eind = README[begin..].find("## 6.").map(|e| begin + e).unwrap_or(README.len());
    &README[begin..eind]
}

/// De vaste uitleg voor het model. Die blijft altijd gelijk, zodat de motor hem maar één keer hoeft te lezen.
pub fn systeemtekst() -> String {
    format!(
        "Je helpt Jaap Wortel (blind, werkt met een schermlezer) met Jaap's Programmeertaal: een programmeertaal in gewone \
Nederlandse zinnen. Je schrijft ALLEEN zinnen in deze taal.\n\
Regels:\n\
- Gebruik uitsluitend zinnen zoals in de lijst hieronder. Verzin geen nieuwe soorten zinnen.\n\
- Eén zin per regel. Geen uitleg, geen opsommingstekens, geen aanhalingstekens, geen codeblok.\n\
- Namen (van knoppen, vakken, getallen) kies je zelf, kort en duidelijk, in het Nederlands.\n\
- Kan het niet met deze zinnen? Antwoord dan alleen: KAN NIET: gevolgd door een korte reden in het Nederlands.\n\n\
{}",
        zinnenlijst()
    )
}

/// De vraag zelf: de wens, en het programma tot nu toe (de laatste 120 regels).
pub fn vraagtekst(wens: &str, programma: &str) -> String {
    let regels: Vec<&str> = programma.lines().collect();
    let van = regels.len().saturating_sub(120);
    let stuk = regels[van..].join("\n");
    if stuk.trim().is_empty() {
        format!("Het programma is nog leeg.\n\nWens: {}\n\nSchrijf de zinnen.", wens.trim())
    } else {
        format!(
            "Dit is het programma tot nu toe:\n{}\n\nWens: {}\n\nSchrijf alleen de zinnen die ERBIJ moeten (onderaan).",
            stuk,
            wens.trim()
        )
    }
}

/// Haalt de zinnen uit het antwoord van het model: zonder codeblok, opsommingstekens en aanhalingstekens.
pub fn haal_regels(antwoord: &str) -> Vec<String> {
    let mut uit = Vec::new();
    for r in antwoord.lines() {
        let mut r = r.trim();
        if r.starts_with("```") || r.is_empty() {
            continue;
        }
        for begin in ["- ", "* ", "• "] {
            if let Some(rest) = r.strip_prefix(begin) {
                r = rest.trim();
            }
        }
        // "1. Maak ..." of "1) Maak ..."
        let cijfers = r.chars().take_while(|c| c.is_ascii_digit()).count();
        if cijfers > 0 && cijfers < 3 {
            let rest = &r[cijfers..];
            if let Some(rest) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
                r = rest.trim();
            }
        }
        let mut r = r.trim_matches('`').trim();
        // Alleen aanhalingstekens weghalen die om de hele zin staan ("Toon "klaar"" blijft heel).
        if r.len() >= 2 && r.starts_with('"') && r.ends_with('"') && r.matches('"').count() == 2 {
            r = r[1..r.len() - 1].trim();
        }
        if !r.is_empty() {
            uit.push(r.to_string());
        }
    }
    uit
}

/// Wat het model antwoordde: zinnen, of eerlijk "kan niet".
#[derive(Debug, PartialEq)]
pub enum Antwoord {
    Regels(Vec<String>),
    KanNiet(String),
}

pub fn lees_antwoord(tekst: &str) -> Antwoord {
    let t = tekst.trim();
    for r in t.lines() {
        let laag = r.trim().trim_start_matches(['-', '*', ' ']).to_lowercase();
        if let Some(p) = laag.find("kan niet:") {
            let reden = r.trim().trim_start_matches(['-', '*', ' ']);
            let reden = reden.get(p + "kan niet:".len()..).unwrap_or("").trim();
            return Antwoord::KanNiet(if reden.is_empty() { "Het model weet niet hoe dat moet.".into() } else { reden.to_string() });
        }
    }
    Antwoord::Regels(haal_regels(t))
}

/// Controleert de nieuwe zinnen met de taal zelf: het programma plus de nieuwe zinnen eronder.
/// Geeft de fouten die bij de nieuwe zinnen horen (leeg = alles goed).
pub fn controleer(programma: &str, regels: &[String]) -> Vec<String> {
    if regels.is_empty() {
        return vec!["Er kwamen geen zinnen terug.".into()];
    }
    let oud = programma.trim_end();
    let aantal_oud = if oud.is_empty() { 0 } else { oud.lines().count() };
    let samen = if oud.is_empty() { regels.join("\n") } else { format!("{}\n{}", oud, regels.join("\n")) };
    let oude_fouten = if oud.is_empty() { 0 } else { crate::lees(oud).meldingen.len() };
    let uitslag = crate::lees(&samen);
    let mut fouten: Vec<String> = uitslag
        .meldingen
        .iter()
        .filter(|m| m.regel > aantal_oud)
        .map(|m| format!("Regel \"{}\": {}", regels.get(m.regel - aantal_oud - 1).map(|s| s.as_str()).unwrap_or(""), m.tekst))
        .collect();
    // Een zin onderaan kan ook een fout in een eerdere regel veroorzaken (bijvoorbeeld een blok dat niet sluit).
    if fouten.is_empty() && uitslag.meldingen.len() > oude_fouten {
        fouten = uitslag.meldingen.iter().skip(oude_fouten).map(|m| format!("Regel {}: {}", m.regel, m.tekst)).collect();
    }
    fouten
}

// ---------------------------------------------------------------- de motor op deze computer

struct Draaiend {
    kind: Child,
    model: PathBuf,
}

static MOTOR: Mutex<Option<Draaiend>> = Mutex::new(None);

fn adres() -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], POORT))
}

/// Start de motor (als hij nog niet draait) en wacht tot hij klaar is. Het laden duurt de eerste keer even.
pub fn zorg_voor_motor(b: &Bestanden) -> Result<(), String> {
    let mut g = MOTOR.lock().map_err(|_| "De AI-hulp is in de war. Start het programma opnieuw.".to_string())?;
    if let Some(d) = g.as_mut() {
        if d.model == b.model && matches!(d.kind.try_wait(), Ok(None)) && gezond() {
            return Ok(());
        }
        let _ = d.kind.kill();
        *g = None;
    }
    let mut c = Command::new(&b.motor);
    c.arg("-m").arg(&b.model).args(["--host", "127.0.0.1", "--port", &POORT.to_string(), "-c", "8192", "--no-webui"]);
    if let Some(map) = b.motor.parent() {
        c.current_dir(map);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW: geen zwart venster
    }
    let kind = c.spawn().map_err(|e| format!("De AI-motor starten lukte niet: {}", e))?;
    *g = Some(Draaiend { kind, model: b.model.clone() });
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(300) {
        if gezond() {
            return Ok(());
        }
        if let Some(d) = g.as_mut() {
            if !matches!(d.kind.try_wait(), Ok(None)) {
                *g = None;
                return Err("De AI-motor stopte meteen. Misschien is er niet genoeg werkgeheugen vrij: sluit andere programma's en probeer het opnieuw.".into());
            }
        }
        std::thread::sleep(Duration::from_millis(700));
    }
    Err("De AI-motor werd niet op tijd klaar.".into())
}

/// Stopt de motor (bij het afsluiten van de editor), zodat hij geen geheugen blijft gebruiken.
pub fn stop_motor() {
    if let Ok(mut g) = MOTOR.lock() {
        if let Some(mut d) = g.take() {
            let _ = d.kind.kill();
            let _ = d.kind.wait();
        }
    }
}

fn gezond() -> bool {
    match http("GET", "/health", "", Duration::from_secs(3)) {
        Ok((200, body)) => body.contains("ok"),
        _ => false,
    }
}

/// Een heel klein HTTP-verzoek naar de motor op deze computer (alleen 127.0.0.1).
fn http(methode: &str, pad: &str, body: &str, wacht: Duration) -> Result<(u16, String), String> {
    let mut s = TcpStream::connect_timeout(&adres(), Duration::from_secs(3)).map_err(|e| e.to_string())?;
    s.set_read_timeout(Some(wacht)).map_err(|e| e.to_string())?;
    let verzoek = format!(
        "{} {} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        methode,
        pad,
        body.len(),
        body
    );
    s.write_all(verzoek.as_bytes()).map_err(|e| e.to_string())?;
    let mut alles = Vec::new();
    s.read_to_end(&mut alles).map_err(|e| e.to_string())?;
    let tekst = String::from_utf8_lossy(&alles).to_string();
    let (kop, rest) = tekst.split_once("\r\n\r\n").ok_or("Onbekend antwoord van de AI-motor.")?;
    let code = kop.split_whitespace().nth(1).and_then(|c| c.parse().ok()).unwrap_or(0);
    let body = if kop.to_ascii_lowercase().contains("transfer-encoding: chunked") { ontknip(rest) } else { rest.to_string() };
    Ok((code, body))
}

fn ontknip(s: &str) -> String {
    let mut uit = String::new();
    let mut rest = s;
    while let Some((grootte, na)) = rest.split_once("\r\n") {
        let n = usize::from_str_radix(grootte.trim(), 16).unwrap_or(0);
        if n == 0 || na.len() < n {
            break;
        }
        uit.push_str(&na[..n]);
        rest = na[n..].trim_start_matches("\r\n");
    }
    uit
}

/// Tekst veilig in JSON zetten.
pub fn json_tekst(s: &str) -> String {
    let mut u = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => u.push_str("\\\""),
            '\\' => u.push_str("\\\\"),
            '\n' => u.push_str("\\n"),
            '\r' => u.push_str("\\r"),
            '\t' => u.push_str("\\t"),
            c if (c as u32) < 0x20 => u.push_str(&format!("\\u{:04x}", c as u32)),
            c => u.push(c),
        }
    }
    u.push('"');
    u
}

/// Leest de waarde van een tekstveld uit JSON (het eerste "naam":"..." na `na`).
pub fn json_veld(json: &str, na: &str, naam: &str) -> Option<String> {
    let begin = json.find(na).map(|p| p + na.len()).unwrap_or(0);
    let sleutel = format!("\"{}\"", naam);
    let p = json[begin..].find(&sleutel)? + begin + sleutel.len();
    let rest = json[p..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut uit = String::new();
    let mut tekens = rest.chars();
    while let Some(c) = tekens.next() {
        match c {
            '"' => return Some(uit),
            '\\' => match tekens.next()? {
                'n' => uit.push('\n'),
                'r' => uit.push('\r'),
                't' => uit.push('\t'),
                'b' | 'f' => {}
                'u' => {
                    let h: String = tekens.by_ref().take(4).collect();
                    let mut code = u32::from_str_radix(&h, 16).ok()?;
                    if (0xD800..0xDC00).contains(&code) {
                        // Tweede helft van een teken buiten het basisvlak (zoals een emoji).
                        let _ = tekens.next();
                        let _ = tekens.next();
                        let l: String = tekens.by_ref().take(4).collect();
                        let laag = u32::from_str_radix(&l, 16).ok()?;
                        code = 0x10000 + ((code - 0xD800) << 10) + (laag - 0xDC00);
                    }
                    uit.push(char::from_u32(code).unwrap_or('?'));
                }
                o => uit.push(o),
            },
            c => uit.push(c),
        }
    }
    None
}

fn vraag_model(systeem: &str, vraag: &str) -> Result<String, String> {
    let body = format!(
        "{{\"messages\":[{{\"role\":\"system\",\"content\":{}}},{{\"role\":\"user\",\"content\":{}}}],\"temperature\":0.3,\"max_tokens\":1500,\"cache_prompt\":true,\"chat_template_kwargs\":{{\"reasoning_effort\":\"low\"}}}}",
        json_tekst(systeem),
        json_tekst(vraag)
    );
    let (code, antwoord) = http("POST", "/v1/chat/completions", &body, Duration::from_secs(900))
        .map_err(|e| format!("De AI-motor gaf geen antwoord: {}", e))?;
    if code != 200 {
        return Err(format!("De AI-motor gaf een fout (code {}).", code));
    }
    json_veld(&antwoord, "\"message\"", "content").ok_or_else(|| "Ik begreep het antwoord van de AI-motor niet.".into())
}

/// De uitkomst voor de editor.
#[derive(Debug, PartialEq)]
pub enum Uitkomst {
    /// Gecontroleerde zinnen: alles klopt volgens de taal.
    Regels(Vec<String>),
    /// Het model zegt zelf dat het niet kan, met de reden.
    KanNiet(String),
    /// Na twee pogingen klopten de zinnen nog niet. Met de zinnen en de fouten, voor de eerlijkheid.
    KloptNiet { regels: Vec<String>, fouten: Vec<String> },
}

/// Vraagt de AI-hulp om een wens om te zetten in zinnen. Draait lang (tot enkele minuten): roep dit aan op de
/// achtergrond. Er komt NIETS in het programma: dat doet de editor pas na "ja".
pub fn vraag(b: &Bestanden, wens: &str, programma: &str) -> Result<Uitkomst, String> {
    zorg_voor_motor(b)?;
    let systeem = systeemtekst();
    let mut vraagtekst = vraagtekst(wens, programma);
    let mut laatste = (Vec::new(), Vec::new());
    for poging in 0..2 {
        let tekst = vraag_model(&systeem, &vraagtekst)?;
        match lees_antwoord(&tekst) {
            Antwoord::KanNiet(r) => return Ok(Uitkomst::KanNiet(r)),
            Antwoord::Regels(regels) => {
                let fouten = controleer(programma, &regels);
                if fouten.is_empty() {
                    return Ok(Uitkomst::Regels(regels));
                }
                if poging == 0 {
                    vraagtekst = format!(
                        "{}\n\nJe vorige zinnen waren:\n{}\n\nDe taal vond deze fouten:\n{}\n\nSchrijf de zinnen opnieuw, zonder deze fouten.",
                        vraagtekst,
                        regels.join("\n"),
                        fouten.join("\n")
                    );
                }
                laatste = (regels, fouten);
            }
        }
    }
    Ok(Uitkomst::KloptNiet { regels: laatste.0, fouten: laatste.1 })
}

/// Is er een motor bezig? (voor de proeven)
pub fn draait() -> bool {
    MOTOR.lock().map(|g| g.is_some()).unwrap_or(false)
}

/// Grootte van het model in GB, voor de uitleg.
pub fn grootte_gb(p: &Path) -> f64 {
    std::fs::metadata(p).map(|m| m.len() as f64 / 1e9).unwrap_or(0.0)
}
