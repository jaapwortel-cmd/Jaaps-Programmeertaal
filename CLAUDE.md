# Jaap's Programmeertaal

Programmeertaal in gewone Nederlandse zinnen, gemaakt voor Jaap Wortel. Rust, zonder extra pakketten.

## Met Jaap praten

- Nederlands, eenvoudige taal (B1), met "je" en "jij".
- Jaap is blind, werkt met JAWS, NVDA en dicteren. Korte uitleg, duidelijke stappen. Jaap schrijft zelf geen code.
- Bij een keuze die alleen Jaap kan maken: één duidelijke vraag, en wachten. Niet gokken.
- Eerlijk zijn over wat wel en niet werkt; niets mooier maken dan het is.

## De belangrijkste regels

- Vaste regels, geen AI in de taal zelf. ENIGE UITZONDERING (Jaap, 22 nov 2026: "doe maar die GPT Oss"): de AI-hulp in
  `motor/src/ai_hulp.rs` (gpt-oss 20B via llama-server, alleen 127.0.0.1, geen internet, geen pakketten). Alleen als extra bij
  Ctrl+E (niet begrepen of "kan nog niet"), alleen na Ja, elke zin eerst gecontroleerd met motor::lees, pas na Ja in de tekst.
  `motor/tests/geen_ai.rs` controleert: nergens anders AI/verbindingen, en ai_hulp.rs praat alleen met 127.0.0.1.
- Onbekende zin: niet gokken, één vraag of één ja/nee-voorstel. Tekst verandert pas na "ja".
- Tegenstrijdige of niet-aansluitende zinnen: stoppen en vragen.
- Alles toetsenbord en schermlezer: alleen gewone Windows-onderdelen (menubalk, EDIT, BUTTON, MessageBox).
- Geen andere Rust-pakketten: Windows-functies rechtstreeks (extern "system").

## Opbouw

- `motor`: tekst -> ontleden -> controle -> rustcode (+ looptijd/looptijd.rs) -> bouwen. Los van het scherm (voor Bouwmaatje).
- `motor/src/installatie.rs` + `motor/looptijd/installatie.rs`: installatiebestand en licentie (Jaaps wens 17 nov 2026).
- `editor`: Windows-editor (F5, F7, F8, Ctrl+F8, F9, F6, Shift+F6, F1).
- De Rust-compiler (1.97.0, x86_64-pc-windows-gnu, zonder cargo/rustdoc/lld) gaat mee in de map `rust` van de installatie
  (Jaaps keuze 17 nov 2026: "meteen A"). Bouwen met `-C link-self-contained=yes`.
- Nieuwe zinnen: in ontleden.rs, controle.rs, beschrijf.rs, rustcode.rs (+ looptijd), tests in motor/tests, handleiding
  (docs/Handleiding.txt) en README (lijst met zinnen en "Wat nog niet werkt") bijwerken, en Wijzigingen.txt.

## Bouwen en testen

- `cargo test --workspace` (tests bouwen echte programma's met rustc).
- Windows-build vanaf Linux: `cargo build --release --target x86_64-pc-windows-gnu --config 'target.x86_64-pc-windows-gnu.linker="x86_64-w64-mingw32-gcc"'`.
- Wine + Xvfb werkt voor proeven (ook de Windows-rustc met link-self-contained).
- Bouwstraat: `.github/workflows/bouwen.yml`; installatiebestand bij de uitgave "proef" (te groot voor de tak exe-builds).
- Bouwminuten sparen (zoals bij Jaaps andere programma's): wijzigingen verzamelen en samen pushen.

## Werkafspraken

- Niets veranderen aan Jaaps andere repositories. Zichtbaarheid van deze repository niet veranderen.
- Geen wachtwoorden, sleutels of persoonlijke gegevens in de code.
- Wensenlijst: zie de opdracht in README ("Wat nog niet werkt"). "Motorschrijver": eerst voorbeelden aan Jaap vragen.

## Keuzes van Jaap (17 nov 2026)

- Rust in de installatie ("meteen A"); het programma zelf ook in Rust.
- Installatiebestand en eigen licentie voor zijn programma's, beschreven met zinnen (Ctrl+F8).
- Eigen privacyverklaring (zinnen of bestand): bij installeren, als Privacyverklaring.txt, Shift+F1 in het programma.
- Bestand van elders met bovenaan "Dit is code/een omschrijving voor het programma X": EERST VRAGEN wat ermee moet
  (Ja = als code toevoegen aan X.txt en controleren, Nee = notitie in "X notities.txt", Annuleren = gewoon openen).
  Programma's staan in Documenten\Jaaps Programmeertaal.
- Ondertekenen met een ZELFGEMAAKT certificaat (New-SelfSignedCertificate via Windows PowerShell, CurrentUser\My,
  5 jaar). Eerlijk melden: andere computers blijven waarschuwen. Menu: mijn certificaat vertrouwen op deze computer.
- Engelse basiszinnen (motor/src/engels.rs), omzetten naar het Engels met vaste regels, eigen woorden
  (%APPDATA%\Jaaps Programmeertaal\Mijn eigen woorden.txt, "laat zien = toon"); na "Ja" op een tikfout: vragen of het
  onthouden mag.
- "Motorschrijver": nog steeds eerst drie voorbeelden aan Jaap vragen.
- Geen gekocht certificaat (Jaap, 17 nov 2026): alleen het eigen certificaat. Niet meer op de lijst zetten.

## Opdrachten in gewone zinnen (Jaap, 17 nov 2026)

- Jaap wil tegen zijn programma praten zoals tegen Claude Code. Editor: Ctrl+E (opdracht) en Ctrl+F (zoeken in wat je kunt
  zeggen). `motor/src/opdrachten.rs` = editorfuncties (vaste woordgroepjes, dicteerfouten zoals "installatie Stant", "Exxon",
  "error" = editor); `motor/src/wensen.rs` = verzoeken omzetten in taalzinnen (altijd eerst ja/nee), of eerlijk "kan nog niet"
  + wensenlijst (%APPDATA%\Jaaps Programmeertaal\Mijn wensen.txt). Eigen opdrachten: Mijn eigen opdrachten.txt.
- Nieuwe verzoeken van Jaap (uit zijn berichten en zijn andere repos) toevoegen aan die tabellen + tests in
  motor/tests/alles_wat_rust_kan.rs. Geen privé-dingen in wat gebruikers zien.
- Opdrachtvak in eigen programma's alleen met de zin "Geef mijn programma een opdrachtvak" (Jaap: niet in elk programma).
- Je zinnen gaan mee in de .exe (static JOUW_ZINNEN met merktekens); Ctrl+O op een .exe haalt ze terug.

## Stand 17 nov 2026 (avond)

- Gebouwd: websites (website.rs, F5 = Firefox), internetradio (47 zenders uit Computerhulp Maatje + radio-browser), Word/PDF lezen
  (eigen inflate), 3D-geluid (WAV), werkbalk, QR-codes (getest met zxing), venstergedrag, reservekopie, Jaaps zinnen (jaaps_zinnen.rs).
- Jaap wil: het programma VRAGEN om iets te maken ("maak een internetradio voor me") en dan het hele programma krijgen. Begonnen:
  wensen.rs geeft bij radio/website het voorbeeldprogramma als voorstel. Volgende stap: meer sjablonen (zoals zijn Audio Editor:
  radio met landen/zenderlijst, opnemen, enz.). Jaap kijkt zelf hoe zijn Audio Editor werkt.

## 18 nov 2026

- Motoren (motor/src/motoren.rs, motor/motoren/*.txt): "Gebruik de motor X" voegt eigen zinnen toe (ingebouwd Radio, Brief, Quiz;
  eigen in Documenten\Jaaps Programmeertaal\Motoren of JAAPTAAL_MOTOREN). Jaap gaf zelf geen voorbeelden: "zet er drie in".
- Broncode van Jaaps programma's: Jaap koos "alleen de openbare programma's" (de repo Jaaps-Programmeertaal is OPENBAAR);
  daarna wilde hij voorbeelden in zijn taal zonder iets privé. Dus: voorbeelden/Mijn boekhouding, werkuren, computerhulp,
  radiostudio, brievenlezer, bestandsbrug. Geen privé-code van andere programma's in deze repo zetten.
- Spraak (System.Speech via PowerShell; geen Nederlands), berichten tussen computers (PowerShell TCP, poort 51515), COM-poort
  (System.IO.Ports). Website: knop, citaat, stap, onderaan, kleuren, 404 + .htaccess, meta/og/JSON-LD.

## Ondertekenen (Jaap, 18 nov 2026)

- Elk nieuw programma en elke nieuwe versie (.exe en installatiebestand) wordt ondertekend met Jaaps eigen certificaat
  "CN=Jaap Wortel" (zelfgemaakt, geldig tot 18 nov 2031, SHA1-vingerafdruk 5E:93:31:C6:8A:1C:D3:A2:98:16:74:78:AF:06:CE:82:F4:19:5A:E1).
  Het openbare deel staat in `Certificaat Jaap Wortel.cer` in deze repo.
- Jaap ondertekent niet zelf: Claude doet het, zonder dat Jaap daarom hoeft te vragen.
- Deze repo is OPENBAAR: de geheime sleutel komt hier nooit in, ook niet in een log of zip. Waar de sleutel staat, staat
  in de afspraken van Jaaps privé-programma's (bijvoorbeeld Webbox-Playlist-Maker).
- Eerlijk tegen Jaap: Windows SmartScreen blijft waarschuwen, want het is een zelfgemaakt certificaat.

## Pakketten opzoeken (Jaap, 18 nov 2026)

- Voordat je een pakket toevoegt (crate, NuGet, npm, ...) of een nieuwe functie bouwt: eerst op internet kijken of er
  een goed, actueel pakket voor is (bijvoorbeeld crates.io en docs.rs, nuget.org), welke versie de nieuwste stabiele is
  en hoe het nu werkt. Vertrouw niet alleen op je eigen kennis: die kan verouderd zijn.
- Wat je zo leert (pakket, versie, hoe het werkt, valkuilen) kort hier in CLAUDE.md zetten, zodat een volgende sessie
  het ook weet.
- Afspraken van dit programma over pakketten gaan voor (bijvoorbeeld "geen extra pakketten" of vaste versies).
