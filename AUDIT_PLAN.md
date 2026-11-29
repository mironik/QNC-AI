# QNC-AI: plan stabilizacije

Stanje: grana `claude/agitated-agnesi-fa4d28`, commit `5c93145`, 2026-11-29. Prati `ARCHITECTURE.md`;
oznake finesa (DB-1, PL-3, ST-4 …) su iz njegova poglavlja 4.

## Kako čitati plan

- **Prioritet.** `KRITIČNO`: gubitak ili kvar korisnikovih podataka, ili cijela funkcija ne radi.
  `VISOKO`: zastoj, rušenje ili krivi rezultat u stvarnom radu. `SREDNJE`: trošak, rubni slučaj, dug.
- **Status dokaza.** `PROVJERENO`: redak sam ponovno pročitao i potvrdio. `IZ ČITANJA`: nalaz iz prolaza
  kroz podsustav, nije ponovno provjeren. `NEPROVJERENO`: ovisi o nečemu što nije pročitano; prvi korak
  popravka je potvrditi.
- Ništa nije građeno ni pokretano. Nijedan nalaz nije reproduciran u radu.
- Putanje bez prefiksa su ispod `crates/`.
- **Pravila za izvođača (Opus 5.5):** jedan popravak, jedan commit; prije izmjene ponašanja promijeniti
  pravilo u `AGENTS.md` 3a ako ga dira; ne dirati navedene finese; ne pokretati debug gradnju (disk je
  gotovo pun), testove u release profilu; conformance mora ostati na 16 poznatih grešaka ili manje;
  testovi nikad ne pišu u stvarni projekt, kartica je samo za čitanje.

## Sažetak

| Područje | KRITIČNO | VISOKO | SREDNJE |
|---|---|---|---|
| A. Rust konkurentnost i rad u stvarnom vremenu | 1 | 13 | 14 |
| B. SQLite integritet i brzina | 4 | 9 | 10 |
| C. Arhitektura, rubni slučajevi, panike | 3 | 13 | 15 |

Prvih pet za izvesti: B-K1, C-K1, C-K2, B-K3, A-K1. Poglavlje D su odluke korisnika od 2026-11-29 (imaju
prednost pred svakim „ovisi o odluci" u stavkama), što je još otvoreno i novi posao koji iz odluka
proizlazi; poglavlje E su poznati testovi koji padaju. Po odluci D-6 stavka B-V5 se ne izvodi.

---

## A. Rust konkurentnost i performanse u stvarnom vremenu

### A-K1 · KRITIČNO · Nakon završenog čitanja zvuka ostatak klipa prepisuje se kao jedan blok

- **Status:** PROVJERENO.
- **Lokacija:** `qnc-transcribe-run/src/lib.rs:281-284`, funkcija `hear_while_read`.
- **Problem:** kad je `read.done`, kraj bloka je cijela duljina uzoraka. Čitanje je brže od slušanja, pa je
  drugi blok obično sav ostatak klipa. `on_progress` se javlja tek nakon bloka, pa se dio prijepisa
  (`keep_part`) i ustupanje kraćem klipu dogode jednom, nakon oko 30 s, i više nikad. Prekid ili pad u
  12. minuti klipa od 13,5 min nastavlja od oko 0:30. Cijeli ostatak se kopira i preuzorkuje odjednom:
  oko 1,9 GB za klip od 72 min, po radniku.
- **Povezane finese (NE DIRATI):** TR-1 (prozor 35 s i preklop 2 s), TR-2 (`padded`, rezanje linija),
  TR-3 (`after_kept`), TR-10 (pravila reda).
- **Plan:** kraj bloka uvijek ograničiti na „obrađeno + prozor"; zadnji blok je onaj kod kojeg je čitanje
  gotovo i kraj jednak duljini. Rezanje na tihom mjestu ostaje za svaki blok koji nije zadnji. Ne mijenjati
  veličinu prozora ni preklop.
- **Uvjet verifikacije:** na klipu od 10 min u logu se `Progress::Heard` javlja otprilike svakih 30 s;
  prekid u 8. minuti i ponovni red nastavlja blizu 8. minute; vršna memorija radnika ne raste s duljinom
  klipa.

### A-V1 · VISOKO · Gubitak zvučnog uređaja izgleda kao vječni podbačaj

- **Status:** IZ ČITANJA (stanje `Failed` potvrđeno u `queue.rs`, obrada u engineu posredno).
- **Lokacija:** `qnc-audio-output/src/queue.rs:339-342`; `qnc-broadcast-engine/src/lib.rs:598,651,681-712`;
  `AudioOutput::wait_ack`.
- **Problem:** `Status::Failed` znači i „uređaj je pao" i „podbačaj". Nakon iskopčavanja USB ili HDMI
  zvuka player pokušava oporavak bez kraja, slika stoji, a sučelje ne dobiva `PlaybackError`.
  `wait_ack` pritom blokira nit playera do 3 s.
- **Povezane finese:** PL-8 (oporavak bez izmišljenog PCM-a), PL-11, PL-12, PL-13.
- **Plan:** izložiti `device_failed` kao zaseban ishod; engine ga vraća kao grešku umjesto ponovnog
  naoružavanja; ograničiti broj uzastopnih neuspjelih oporavaka. Što slijedi nakon greške je odluka D-9.
- **Uvjet verifikacije:** iskopčati izlazni uređaj tijekom playa; u `View.error` stiže greška u roku od
  nekoliko sekundi.

### A-V2 · VISOKO · Kontrolna veza playera: nova TCP veza po zahtjevu i neograničeno prozivanje

- **Status:** IZ ČITANJA; iscrpljivanje priključaka NEPROVJERENO.
- **Lokacija:** `qnc-player-client/src/connection.rs:118,602,688-689,894-897,926-938`;
  `tools/qnc-player-runner/src/control.rs:133`.
- **Problem:** svaki zahtjev otvara novu vezu i novu nit na poslužitelju. `pending_cue_frame` se briše
  samo kad nosač stigne na cilj, pa odbijen cue ili neuspjela priprema ostavljaju klijenta da proziva
  svake 1 ms do sljedećeg uspješnog cuea.
- **Povezane finese:** PL-20 (blokirajuće spojnice, rok 2 s), PL-21 (sažimanje cueova).
- **Plan:** (a) brisati `pending_cue_frame` kad odgovor nosi `CommandRejected` ili `PlaybackError`, ili
  nakon oko 2 s; (b) koristiti trajnu vezu koju poslužitelj već podržava. Odlučeno (D.2, točka 8): trajna
  veza, uz uvjete koji tamo pišu.
- **Uvjet verifikacije:** cue izvan raspona; broj zahtjeva stanja u logu `player-client` ne raste iznad
  ritma okvira; `netstat` ne pokazuje gomilanje veza u `TIME_WAIT`.

### A-V3 · VISOKO · Sinkrono otvaranje dekodera na niti playera

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-broadcast-engine/src/backfill.rs:137,140`, poziv iz `Runtime::tick` (`lib.rs:594`).
- **Problem:** 600 ms nakon svakog stajanja `BackFill::tick` otvara dekoder na niti playera i dijeli bravu
  s pozadinskim otvaranjem; zastoj 70–350 ms ili dulje. Put greške zatvara dekodere na istoj niti.
- **Povezane finese:** PL-23 (otvaranje i zatvaranje u pozadini), PL-25.
- **Plan:** koristiti postojeće pozadinsko otvaranje i čekati ga u radniku punjenja; zatvaranje na grešci
  predati niti za umirovljenje.
- **Uvjet verifikacije:** trajanje otkucaja oko zapisa `backfill start` u dijagnostici ostaje ispod jednog
  intervala slike.

### A-V4 · VISOKO · Domaćin vanjskog ekrana može vrtjeti petlju na najvišem prioritetu

- **Status:** IZ ČITANJA; okidač na stvarnom hardveru NEPROVJERENO.
- **Lokacija:** `tools/qnc-program-output-host/src/vblank.rs:48`, `render.rs:215-218`, `main.rs:122-157`.
- **Problem:** rezultat čekanja vblanka se ne gleda, a `Outdated`/`Lost` se vraća bez spavanja. S
  ugašenim ili iskopčanim ekranom petlja bez ritma na `TIME_CRITICAL` izgladni player i sučelje.
- **Povezane finese:** PL-19.
- **Plan:** vratiti ishod čekanja; kad čekanje ne uspije ili okretaj traje manje od 2 ms, spavati jedno
  osvježavanje.
- **Uvjet verifikacije:** ugasiti vanjski ekran tijekom rada; domaćin ne prelazi nekoliko posto procesora.

### A-V5 · VISOKO · Cjevovod stderr se ne prazni dok roditelj piše ili čita (tri mjesta)

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-program-render/src/lib.rs:516-537` (`encode_picture`);
  `qnc-unit-join/src/lib.rs:153-177` (`meter`); `qnc-ffmpeg-decode/src/lib.rs:509-555`
  (`run_filmstrip_command`); `qnc-media-optimize/src/lib.rs:118,139-156`.
- **Problem:** stderr ffmpega je cijev koja se čita tek nakon izlaza. Ako ffmpeg napiše više nego stane u
  cijev (oštećen izvor), stane; roditelj čeka na stdin ili stdout. Render i export tada vise bez kraja
  (export nema prekid, C-V9).
- **Povezane finese:** RN-13, RN-14, RN-19, RN-20.
- **Plan:** na svakom mjestu jedna nit koja čita stderr u ograničeni tekst (uzorak već postoji u
  `qnc-ffmpeg-decode/src/lib.rs:328-332`), ili stderr u privremenu datoteku. Argumente ffmpega ne dirati.
- **Uvjet verifikacije:** lažni ffmpeg koji piše 1 MB na stderr; sva četiri puta završavaju greškom, ne
  vise.

### A-V6 · VISOKO · Nit čitanja unaprijed vrti se na bloku koji ne uspijeva

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-media-readahead/src/lib.rs:429-439`, izbor u `:469-496`.
- **Problem:** nakon neuspjelog čitanja nit odmah bira isti blok, bez pauze. Izvađena kartica uz pauziran
  player daje petlju neuspjelih čitanja.
- **Povezane finese:** RN-22.
- **Plan:** preskočiti blokove u skupu neuspjelih, ili spavati nakon greške.
- **Uvjet verifikacije:** ručka datoteke koja vraća grešku; brojač prolaza ostaje ravan.

### A-V7 · VISOKO · Neomeđen zvuk u memoriji za slušanje izjava i cijeli klip kao jedan zahtjev

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-wave-worker/src/lib.rs:617-623`; `tools/qnc-ingest-worker/src/transcribe.rs:245-249,300`;
  `qnc-transcribe-run/src/lib.rs:718-750` (`hear_statement`, `whole`).
- **Problem:** radnik vala skuplja cijeli prvi kanal svakog klipa (do 8 čitača) i stavlja kopiju na 16 kHz
  u red bez granice. `hear_statement` šalje cijeli klip kao jedan WAV u base64, bez prekida i bez dijela
  koji se čuva. Sat zvuka je oko 0,9 GB u radniku i jednako u plug-inu.
- **Povezane finese:** WK-6, TR-1, TR-18.
- **Plan:** preuzorkovati u komadima tijekom dekodiranja i ograničiti red; dugi klip ostaviti redu
  prijepisa (koji radi po komadima) umjesto cijelog prolaza.
- **Uvjet verifikacije:** vršna memorija radnika na klipu od 40 min ostaje ograničena.

### A-V8 · VISOKO · `call_parts` blokira bez prekida i roka

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-plugin-process/src/lib.rs:242,334`.
- **Problem:** slanje je blokirajući upis višemegabajtne linije; čekanje na `Ready` traje do 600 s bez
  provjere prekida i drži brave plug-ina i prepisivača. Zamrznut program (upravljački program grafike)
  blokira radnika reda i posao zooma do 10 min.
- **Povezane finese:** TR-5, TR-18.
- **Plan:** kraći rok za `Ready` (oko 120 s) prozivan u koracima od 100 ms uz provjeru prekida; upis na
  pomoćnoj niti ili u komadima.
- **Uvjet verifikacije:** lažni plug-in koji spava prije `Ready`; prekid stiže unutar sekunde.

### A-V9 · VISOKO · Prijepis uživo trajno stane za klip nakon prve greške

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-stream-transcript/src/lib.rs:72-79,129-132`.
- **Problem:** `stream()` vraća grešku na prvom neuspjelom komadu ili upisu (zauzeta baza, kraj klipa);
  nit završi, a `running` ostaje postavljen. Tekst uživo ne dolazi dok se ne prikaže drugi klip.
- **Povezane finese:** TR-8.
- **Plan:** grešku komada zapisati i nastaviti od kraja tog komada; očistiti `running` kad nit završi.
- **Uvjet verifikacije:** kratko zaključati bazu tijekom playa; tekst se nastavlja.

### A-V10 · VISOKO · Rok od jednog sata za korak artefakata bez obzira na napredak

- **Status:** IZ ČITANJA.
- **Lokacija:** `tools/qnc-ingest-worker/src/main.rs:233,280-282`.
- **Problem:** rok se mjeri od pokretanja servisa. Kartica čija kopija traje dulje od sata završi servise
  vala i filmstripa greškom; radnik izlazi s kodom 1, a preostali klipovi ostaju bez vala i filmstripa.
- **Povezane finese:** WK-4, WK-9.
- **Plan:** rok obnoviti kad god klip završi ili dok kopija još traje.
- **Uvjet verifikacije:** s privremenim rokom od 60 s i sporim izvorom radnik ne izlazi dok ima napretka.

### A-V11 · VISOKO · Blokirajući ulaz-izlaz na niti sučelja Ingesta i prozora uvoza

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-ingest-application/src/browse.rs:26`, `thumbnails.rs:15`, `dir_confirm.rs:57`,
  `settings.rs:106`, `poll.rs:18,51`; `apps/qnc-ai-card-ingest/src/main.rs:80,202,225-229,422`;
  `apps/qnc-ai-projects/src/main.rs:56,76-77`.
- **Problem:** čitanje konfiguracije, proba 26 diskova, listanje baza, `is_dir` na dijeljenoj mapi, SQLite
  i buđenje radnika rade se na niti koja crta. Uspavani disk ili mrtva dijeljena mapa zamrzne formu;
  raste s brojem baza.
- **Povezane finese:** IN-5, IN-19.
- **Plan:** `refresh_sources` preseliti u nit pregledavanja; radnika buditi iz niti; čitanja baze u
  prozoru uvoza i Projektima u pozadinu s kanalom.
- **Uvjet verifikacije:** s nedostupnim mrežnim čitačem forma i dalje crta svaki okvir (mjerenje u logu
  koraka pokretanja).

### A-V12 · VISOKO · Glavna petlja traya blokira na čitanju baza

- **Status:** IZ ČITANJA.
- **Lokacija:** `apps/qnc-ai-tray/src/main.rs:332,358,419`.
- **Problem:** `card_originals`, `known_card` (čita svaku bazu), `card_base` (stvara bazu, sekunde) i
  `qnc_ingest_base::all` rade se u glavnoj petlji; klikovi na izbornik djeluju kasno.
- **Povezane finese:** WK-16, IN-5.
- **Plan:** odluku o kartici preseliti u nit s kanalom; petlja samo prima ishod.
- **Uvjet verifikacije:** klik na Postavke tijekom prepoznavanja kartice otvara prozor unutar sekunde.

### A-V13 · VISOKO · `Player::drop` čeka radnika na niti sučelja

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-player-client/src/lib.rs:491-497`; `connection.rs:468,773-779`.
- **Problem:** radnik može biti u otvaranju sesije (10 s) ili u gašenju veze (2 + 2 s, prekid, 250 ms).
  Zatvaranje forme može stati do oko 14 s.
- **Povezane finese:** PL-22.
- **Plan:** pri zaustavljanju najprije prekinuti dijete, ili odvojiti čekanje nakon kratkog ograničenog
  roka.
- **Uvjet verifikacije:** zatvoriti formu tijekom otvaranja klipa; prozor nestaje unutar sekunde.

### A — SREDNJE

| Oznaka | Lokacija | Problem | Povezane finese | Plan | Uvjet verifikacije |
|---|---|---|---|---|---|
| A-S1 | `qnc-audio-output/src/curve.rs:73-86` | Krivulja razine čita se u povratnom pozivu u više učitavanja; istodobni `set()` može dati beskonačno ili NaN pojačanje, a `clip()` propušta NaN. | PL-13 | Učitati točku jednom u lokalne varijable, zasićeno oduzimanje, NaN u 0. | Test s istodobnim `set` i čitanjem; izlaz uvijek konačan. |
| A-S2 | `qnc-voice-record/src/lib.rs:207-222` | Povratni poziv snimanja alocira `Vec` i šalje u neomeđen kanal. | SC-2, SC-3 | Unaprijed alociran prsten ili omeđen kanal s brojačem ispuštenih. | Zaustavljen pisač ne povećava memoriju. |
| A-S3 | `qnc-broadcast-engine/src/lib.rs:563`, `player-runner/src/main.rs:140,329-331` | „Očisti" se objavljuje u ritmu petlje (oko 1 kHz) do prve slike; cijelu sesiju za klip samo sa zvukom. | PL-18 | Objaviti samo na promjeni stanja. | Brojač objava u mapi tijekom sesije samo sa zvukom miruje. |
| A-S4 | `qnc-player-frame-transport/src/lib.rs:239-310` | Čitač ne provjerava mjesto ponovno nakon kopije; moguća poderana slika. | PL-16, PL-17 | Ponovno pročitati početak i kraj nakon kopije. | Test s pisanjem tijekom čitanja nikad ne vraća miješanu sliku. |
| A-S5 | `qnc-player-frame-transport/src/wake.rs:73,100` | Jedan ručni događaj za dva čitača; izgubljena buđenja pokriva čekanje od 2 ms (oko 500 buđenja u sekundi po čitaču). | PL-17 | Po jedan samoresetirajući događaj po čitaču; ili dokumentirati. | Broj buđenja u pauzi blizu nule. |
| A-S6 | `qnc-timeline/src/level_lines.rs:35-45,156-171` | Uz krivulju razine svaka točka vala alocira `Vec` u svakom okviru (do 216 000 točaka po traci). | UI-21, UI-22 | `corners()` izračunati jednom po krivulji; bolje predmemorirati zakrivljene točke. | `timed_block("source-dock")` na klipu od 10 min ne raste s krivuljom. |
| A-S7 | `qnc-ui-kit/src/raster.rs:42-48` | Slika monitora se kopira na niti sučelja za svaku sliku (oko 8 MB pri 1080p). NEPROVJERENO može li pozivatelj predati `Arc`. | PL-18 | Primiti postojeći `Arc<[u8]>`. | Bez kopije u profilu playa. |
| A-S8 | `qnc-editorial-application/src/lib.rs:203,368` | Cijela sinkronizacija pogleda radi se nakon svake radnje, s više kloniranja. | — | Zastavica „prljavo": jednom nakon svih radnji okvira. | Brojač sinkronizacija po okviru je 1. |
| A-S9 | `qnc-program-segments/src/lib.rs:477,515,579-587`, `refresh.rs:22,125-128` | Pogled segmenata i val programa kloniraju se svaki okvir; zvuk zooma se gradi i kad zoom nije otvoren. | ST-18 | `Arc` za točke; ključ po reviziji; rani izlaz bez zooma. | Brojač na dugoj priči. |
| A-S10 | `qnc-source-preview/src/lib.rs:388,484-499` | Sredstva koja nedostaju traže se svake sekunde bez kraja, crtanje svakih 15 ms; i kad projekt ne radi filmstrip. | UI-23 | Usporavanje; stati kad je filmstrip isključen u predlošku. | Procesor forme u mirovanju pada. |
| A-S11 | `qnc-desktop-theme/src/lib.rs:88-136`, `qnc-settings-board/src/lib.rs:181-198`, `apps/qnc-ai-card-ingest/src/main.rs:225` | Tema se primjenjuje, raspored postavki parsira i datoteka načina traya čita u svakom okviru. | UI-26 | Jednom, ili na promjenu. | Bez čitanja datoteke u okviru. |
| A-S12 | `qnc-work-progress/src/lib.rs:216`, `run.rs:298`, `qnc-attached-cards` | Napredak ponovno ocjenjuje svaki prijepis svake sekunde; `closing()` otvara dvije baze svake sekunde; kamera se otkriva na svakom disku svake 2 s u svakom prozoru. | WK-7, WK-11 | Predmemorija po klipu; rjeđe prozivanje. | Procesor prozora uvoza u mirovanju. |
| A-S13 | `qnc-smooth-joins/src/lib.rs:130,166`, `qnc-frame-interp/src/lib.rs:91`, `encoder.rs:83-95` | Bez prekida i roka: slike i RIFE, proba enkodera. | RN-11 | Rok i zastavica prekida. | Zamrznut program ne drži nit. |
| A-S14 | `qnc-media-decode/src/process.rs:386-395,717-724`, `qnc-gpu-raster/src/lib.rs:483-505` | Gašenje čeka radnika do 10 s po čitanju; besposlen dekoder proziva svake 2 ms; čitanje s grafičke aktivno čeka do 2 s. | RN-19 | Rok na gašenju; rjeđe prozivanje. | Zatvaranje klipa s izvađenom karticom unutar sekunde. |

---

## B. SQLite: integritet podataka i brzina

### B-K1 · KRITIČNO · Kopije s dviju kartica prepisuju jedna drugu

- **Status:** PROVJERENO (`card_path` nema šifru izvora; odredište iz `copy.rs` IZ ČITANJA).
- **Lokacija:** `qnc-ingest-import-worker/src/plan.rs:72-78` (`card_path`); `copy.rs:87,299-300`.
- **Problem:** odredište kopije je `<projekt>/<original|proxy>/<put na kartici>`. Dvije kartice (ili ista
  nakon formatiranja) s istim putem, npr. `PRIVATE/M4ROOT/CLIP/C0001.MP4`, završe na istoj datoteci. Drugi
  uvoz prepiše provjerenu kopiju prvog klipa, a katalog i dalje pokazuje oba klipa na isti URI: klip A
  svira klip B, sa starim kontrolnim zbrojem. Vrijedi kad jedan projekt kopira s više izvora; link nije
  pogođen.
- **Povezane finese:** IN-11, IN-12, IN-13 (konačno ime bez preimenovanja), DB-20.
- **Plan:** ovisi o odluci D-1. Preporuka: šifra izvora (`volume-<serijski>`) kao prva mapa ispod
  `original` i `proxy`; postojeći projekti zadržavaju stare putove (katalog ih već drži). Minimalno:
  odbiti kopiju kad datoteka postoji i drugi klip je vodi kao svoj uvezeni medij.
- **Uvjet verifikacije:** test s dva izvora i istim relativnim putem; obje datoteke postoje i svaki klip
  pokazuje svoju.

### B-K2 · KRITIČNO · Incoming ili prazan mrežni čitač onesposobi sve izvore

- **Status:** PROVJERENO (`serial_number: None` u `qnc-source-bindings/src/lib.rs:227,269`; obvezan u
  `selection_config.rs:344`).
- **Lokacija:** `qnc-source-bindings/src/lib.rs:227,269`; `qnc-ingest-select/src/selection_config.rs:344`;
  `qnc-ingest-import-worker/src/config.rs:45`.
- **Problem:** izvor bez serijskog broja ruši cijelo `SelectionConfig::load` porukom „source serial_number
  missing". Uz postavljen Incoming (bilo koji način traya), ili čitač bez kartice u načinu Net, nema
  preglednika, Selecta ni postera. Radnik grešku proguta (`unwrap_or_default`), pa svaka kopija pada s
  „source not bound". Isti kvar je već jednom zabilježen (24. 11.) i zaobiđen načinom traya; Incoming ga
  je vratio.
- **Povezane finese:** IN-1, IN-3 (prazan serijski već prolazi provjeru), IN-4.
- **Plan:** ovisi o D-2. Preporuka: izvor bez serijskog broja dobiva prazan serijski u `source_config`
  (put praznog serijskog već postoji); radnik grešku učitavanja izvora javlja, ne guta.
- **Uvjet verifikacije:** test `from_transport_bindings` nakon `with_incoming` vraća izvore; Ingest uz
  postavljen Incoming pokazuje diskove.

### B-K3 · KRITIČNO · Neuspjeli upis ostavlja retke koji ulaze u sljedeći commit dnevnika

- **Status:** PROVJERENO (`?` u retku 209 vraća prije svakog `take`). Koji moduli pišu izvan transakcije
  NEPROVJERENO.
- **Lokacija:** `qnc-db-broker/src/database.rs:204-221`, `ProjectDb::execute`.
- **Problem:** kad upis modula vrati grešku, retci koje su TEMP okidači već uhvatili ostaju u
  `qnc_change_pending` ako je dio upisa prošao izvan transakcije. Sljedeći uspješni upis dobije commit s
  tuđim retcima pod krivom radnjom; Undo tada vraća retke druge operacije.
- **Povezane finese:** DB-6, DB-7, DB-8, DB-9.
- **Plan:** na grešci, za modul s dnevnikom i pisanjem, uzeti retke i odbaciti ih (ili zapisati kao commit
  koji nije korak Undo). Prvi korak: popisati module koji pišu izvan `begin_write`.
- **Uvjet verifikacije:** probni modul s dva samostalna izraza od kojih drugi pada, zatim običan upis;
  commit sadrži samo retke tog upisa.

### B-K4 · KRITIČNO · Kopija baze u priču može izbaciti bazu projekta iz WAL-a

- **Status:** PROVJERENO (bezuvjetni `PRAGMA main.journal_mode = PERSIST`). Uspijeva li promjena u praksi
  NEPROVJERENO (ovisi o drugim otvorenim vezama).
- **Lokacija:** `qnc-ingest-base/src/lib.rs:483`, `copy_tables`.
- **Problem:** ista funkcija kopira u `project.db` (WAL) i u `ai.db` (PERSIST). Bez drugih otvorenih veza
  SQLite prebaci `project.db` u povratni dnevnik; posrednik i katalog zatim rade u tom načinu, gdje čitači
  blokiraju pisce, pa se prozivanja svake 2 s sudaraju s uređivanjem.
- **Povezane finese:** DB-1, DB-2, DB-22, DB-23.
- **Plan:** najprije pročitati način; PERSIST postaviti samo kad nije `wal` (kao `connect` posrednika).
  Odluka D-3 potvrđuje da je `project.db` uvijek WAL.
- **Uvjet verifikacije:** nakon `copy_base_into_story` `PRAGMA journal_mode` na priči vraća `wal`.

### B-V1 · VISOKO · Izmjena i commit dnevnika su dvije transakcije

- **Status:** PROVJERENO (`commit` uzima retke pa otvara `BEGIN IMMEDIATE`).
- **Lokacija:** `qnc-db-broker/src/database.rs:246-265`.
- **Problem:** `take` briše retke prije dodavanja. Ako dodavanje ne uspije (zauzeto dulje od 5 s, pun
  disk) ili proces padne između, izmjena ostaje bez commita, samo uz redak u logu. Kasniji Undo ili
  povratak ranijih commitova na tim retcima odbija se s `changed_since`.
- **Povezane finese:** DB-6, DB-7, DB-26.
- **Plan:** ovisi o D-4. Preporuka: posrednik otvara `BEGIN IMMEDIATE` oko upisa modula s dnevnikom (kao
  `leased`), a commit dnevnika ide u istu transakciju; moduli se ugnježđuju kao savepoint.
- **Uvjet verifikacije:** druga veza drži zaključavanje dulje od roka nakon izmjene; ili su zapisani i
  izmjena i commit, ili nijedno.

### B-V2 · VISOKO · Shema dnevnika se mijenja pri svakom pridruživanju modula

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-project-journal/src/lib.rs:121-129`; poziv `database.rs:230`.
- **Problem:** `DROP VIEW … CREATE VIEW` bez transakcije pri svakom pridruživanju, dakle nakon svakog
  mirovanja od 2 s, u svakom procesu. Posljedice: stalna promjena kolačića sheme, prozor u kojem pogled ne
  postoji, utrka dvaju procesa u kojoj drugi `CREATE VIEW` pada i korisnikov upis se odbija.
- **Povezane finese:** DB-3, DB-7.
- **Plan:** pogled i stupce stvoriti samo kad ih nema (provjera u `sqlite_master`), unutar
  `BEGIN IMMEDIATE`.
- **Uvjet verifikacije:** dvije niti u petlji otvaraju bazu i pišu; nula grešaka.

### B-V3 · VISOKO · Povratak projekta nije atoman preko modula

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-project-restore/src/lib.rs:37-46`.
- **Problem:** proba i primjena su odvojene, a svaki modul primjenjuje u svojoj transakciji. Istodobna
  izmjena ili zauzeta baza između modula ostavlja projekt napola vraćen (priča da, scenarij ne).
- **Povezane finese:** DB-13, DB-14.
- **Plan:** jedna veza i jedna transakcija za sve module; ili, pri grešci u primjeni, već vraćene module
  vratiti njihovim novim `restore` commitom.
- **Uvjet verifikacije:** ubačena greška u primjeni drugog modula; stanje je kao prije povratka.

### B-V4 · VISOKO · `qnc-ingest-base` piše baze izravno, mimo posrednika

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-ingest-base/src/lib.rs:67,165,175,473,525,582,783,871,917`.
- **Problem:** bez zastavice za WAL (zastoj pri zatvaranju); `ALTER` nakon provjere bez transakcije (tray
  i prozor uvoza mogu oba dobiti „duplicate column"); `copy_tables` ubacuje u `virtual_shots` (tablica u
  dnevniku) bez commita, pa povratak na početak nikad ne ukloni te retke.
- **Povezane finese:** DB-1, DB-16, DB-22, DB-23, DB-24.
- **Plan:** najmanje zajednički pomoćnik za otvaranje s pravilima posrednika i provjera plus `ALTER` unutar
  `BEGIN IMMEDIATE`. Cilj: mali modul tablica. Odluka D-5 kaže trebaju li kopirane izjave biti prvi commit
  priče.
- **Uvjet verifikacije:** dva procesa istodobno zovu `set_info`; nula grešaka; conformance ne dobiva nove
  greške.

### B-V5 · VISOKO · Vlasništvo nad povratkom provjerava se samo u pogledu

- **Odluka D-6 (2026-11-29): NE IZVODI SE.** Pravilo vlasnika je pravilo sučelja; kod ostaje.
- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-project-history/src/lib.rs` (`may`, `restore`); `qnc-db-broker` `Attached::restore`.
- **Problem:** ni `qnc_project_restore::restore` ni posrednik ne provjeravaju `project_owner`. Svaki
  proces ili LAN klijent s tokenom za pisanje može vratiti projekt.
- **Povezane finese:** DB-13.
- **Plan:** ovisi o D-6. Ako pravilo vrijedi i za LAN: u posredniku usporediti `public_project_owner` s
  korisnikom iz `request.author`.
- **Uvjet verifikacije:** zahtjev za povratak s tuđim autorom se odbija.

### B-V6 · VISOKO · Uvezi su tri transakcije i djeluju na cijelu bazu

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-ingest-selection-write/src/write.rs:18-24`; `qnc-content-store/src/database.rs:354,377-391`.
- **Problem:** odznači, označi i stavi u red su odvojeni upisi; Select odbija više od 4096 šifri;
  `QueueSelected` stavlja u red svaki označeni redak. Prozor traya i forma na istoj bazi prepisuju jedno
  drugom odabir; mapa s više od 4096 klipova ne može se uvesti.
- **Povezane finese:** DB-28, IN-19.
- **Plan:** jedna operacija koja nosi šifre, u komadima, u jednoj transakciji.
- **Uvjet verifikacije:** test s 5000 klipova; test s dva istodobna odabira.

### B-V7 · VISOKO · Optimizirana kopija s više radnika može biti uzeta dvaput

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-ingest-import-worker/src/process.rs:187-190`; `optimize.rs:18-53`;
  `qnc-content-store/src/database.rs:399-403`.
- **Problem:** kodiranje dulje od 120 s nema otkucaj, pa redak postane star i drugi radnik ga uzme.
  Zahtjev nema vlasnika, pa i stari završetak uspije: dva enkodera pišu istu datoteku.
- **Povezane finese:** IN-11, IN-14.
- **Plan:** predati otkucaj u `optimize::make`; dodati oznaku zahtjeva u otkucaj i završetak.
- **Uvjet verifikacije:** lažni optimizator koji spava 130 s uz dva radnika; jedan završetak.

### B-V8 · VISOKO · Neuspjelo brisanje ostavlja bazu trajno „u zatvaranju"

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-ingest-base/src/lib.rs:83-93`; `qnc-base-admin/src/lib.rs:107-129`.
- **Problem:** postojanje tablice `ingest_base_closing` znači zatvaranje, a nitko je ne briše kad brisanje
  odustane. Prozor baze se odmah zatvara, radnik odmah staje, a tray karticu ponovno ispituje svake 2 s
  bez kraja.
- **Povezane finese:** WK-7, WK-16, WK-21.
- **Plan:** ukloniti tablicu kad petlja brisanja završi greškom, ili zapisati vrijeme i pustiti da istekne.
- **Uvjet verifikacije:** držati datoteku baze otvorenom, obrisati, pustiti, ponovno ubaciti karticu; baza
  radi.

### B-V9 · VISOKO · Vraćanje jednog segmenta mijenja duljinu bez pomaka onoga iza

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-program-db/src/object_undo.rs:78-96`; `store/slots.rs:495-505`.
- **Problem:** „undo izabranog" vraća jedan redak `story_items` i pokreće `finalize`, ali ne pomiče
  korisnikove markere iza segmenta kao `retrim_segment`. Svi kasniji markeri, slotovi i pokrivalice tiho
  skliznu prema A1.
- **Povezane finese:** ST-1, ST-2, ST-9, DB-26.
- **Plan:** za segment usporediti duljinu prije i poslije i pomaknuti markere od kraja za razliku; ili
  odbiti kad se duljina razlikuje.
- **Uvjet verifikacije:** test: skratiti segment s markerom iza, vratiti izabrano; marker je na istoj slici.

### B — SREDNJE

| Oznaka | Lokacija | Problem | Povezane finese | Plan | Uvjet verifikacije |
|---|---|---|---|---|---|
| B-S1 | `qnc-journal-revert/src/lib.rs:59` | Novi stupac u tablici s dnevnikom čini starije commitove nevratljivima (`Some(Null)` nije `None`). | DB-10, DB-12 | Ključ koji nedostaje u starom retku ne provjeravati. | Test s `ALTER` između hvatanja i vraćanja. |
| B-S2 | `qnc-project-journal` | Dnevnik raste bez granice; `stacks()` prolazi sve commitove; `row_history` bez indeksa. | DB-14 | Indeks po tablici; zadržavanje prema D-7. | Vrijeme Unda na projektu s 50 000 commitova. |
| B-S3 | `qnc-change-capture/src/lib.rs:36` | Okidači se stvaraju jednom; tablica stvorena kasnije ili novi stupac ne hvataju se do ponovnog otvaranja. | DB-7 | Provjeriti popis stupaca pri pridruživanju. | Test s kasno stvorenom tablicom. |
| B-S4 | `qnc-project-store/src/lib.rs:169` i većina metoda | Održavanje registra pri svakom pozivu (sjeme predložaka, `icacls` za svaki projekt); `qnc-ingest-base` to zove u gotovo svakoj funkciji koju tray proziva. | DB-20, DB-21 | Jednom po procesu; preskočiti upis bez promjene. | Broj pokretanja `icacls` u minuti traya je nula. |
| B-S5 | `qnc-project-store/src/lib.rs:2153,2203,1859` | Greške čitanja postavki postaju „nema" (`.ok()`); uz zauzet registar brisanje ostavi aktivni projekt na obrisanom, izbor predloška padne na prvi vidljivi. | DB-21 | Razlikovati „nema retka" od greške. | Test sa zaključanim registrom. |
| B-S6 | `qnc-project-store/src/lib.rs:650-657,833-840` | Otvaranje projekta su dva samostalna upisa; pad između preimenovanja mape i commita brisanja ostavlja projekt s mapom `.deleting-`. | DB-17 | Jedna transakcija; pri otvaranju vratiti mapu registriranog projekta. | Test s prekidom nakon preimenovanja. |
| B-S7 | `qnc-base-statements/src/lib.rs:61-70`; `qnc-ingest-base/src/lib.rs:345-346`; `qnc-script/src/lib.rs:1013-1014`; `qnc-story-header/src/lib.rs:309-334` | Višekoračni upisi bez atomnosti: izjava bez dijelova, priča bez veze na bazu, prazna verzija S-Storyja, projekt bez zaglavlja. | DB-23, SC-13 | Jedan upis po cjelini; provjera prije stvaranja; idempotentan ponovni pokušaj. | Ubačena greška u svakom koraku; nema polovičnog stanja. |
| B-S8 | Svaki `attach` modula | `BEGIN IMMEDIATE` za shemu i kad ništa ne nedostaje, pri svakom otvaranju nakon 2 s. | DB-3 | Najprije provjera u `sqlite_master`. | Broj zaključavanja pisca u mirovanju. |
| B-S9 | `qnc-program-db/src/store/slots.rs:213-222,432`, `clip_slots.rs:62-64` | Kvadratna čitanja unutar transakcije upisa (spajanje markera, granice klipova). | ST-1 | Jedno čitanje prije petlje. | Vrijeme upisa na S-Storyju od 200 klipova. |
| B-S10 | `qnc-script-db/src/store.rs:162-166` | Neispravan ili noviji JSON dijelova čita se kao prazan (`unwrap_or_default` uz `deny_unknown_fields`), pa sljedeći upis uništi složenu izjavu. | SC-6, SC-7 | Grešku čitanja `pieces_json` vratiti; ne odbacivati nepoznata polja u spremljenim tipovima. | Test s nepoznatim poljem u retku. |

Ostalo iste težine, bez zasebne stavke: `qnc-stopped-work::stop` čita pa piše bez transakcije;
`FinishImport` piše zbroj u drugom izrazu; `story_undo` i `script_undo` su mrtve tablice u `OWNED`;
`again_while_busy` može čekati oko 23 s (NEPROVJERENO zove li se s niti sučelja).

---

## C. Arhitektonske nekonzistentnosti, rubni slučajevi, panike

### C-K1 · KRITIČNO · „Zaustavi sve, pa Obriši" briše i davno završene baze

- **Status:** PROVJERENO (`ingest.bases` se prazni samo na odgovor „zadrži"; brisanje uzima cijeli popis).
- **Lokacija:** `apps/qnc-ai-tray/src/main.rs:198,205,212-215,540-542`.
- **Problem:** tray pamti svaku bazu koju je otvorio od pokretanja. Odgovor „obriši" na pitanje o
  djelomičnom ingestu briše sve njih, i baze dovršene satima ranije s kopiranim originalima. Štiti samo
  `may_delete` (baza koju projekt već koristi). Tekst pitanja govori o „djelomičnom ingestu".
- **Povezane finese:** WK-15, WK-16, WK-21, DB-17.
- **Plan:** ovisi o D-8. Preporuka: pri zaustavljanju zadržati na popisu samo baze čiji napredak nije
  potpun ili imaju pokrenut prozor; bazu skinuti s popisa kad završi.
- **Uvjet verifikacije:** karticu A uvesti do kraja, pokrenuti karticu B, Zaustavi sve i Obriši; baza A
  postoji.

### C-K2 · KRITIČNO · Fini (Best) zahtjev uništi grubi prijepis koji treba ispraviti

- **Status:** PROVJERENO (`keep_part` sprema dio s `fine: asked.quality == Best`). Posljedica u `save`
  IZ ČITANJA.
- **Lokacija:** `qnc-transcribe-queue/src/lib.rs:294-309`; `qnc-transcript-db/src/store.rs:255-273,351-361`;
  `qnc-transcribe-run/src/lib.rs:149-158`.
- **Problem:** tijekom Best prolaza `on_line` daje sirove linije hrvatskog modela. `keep_part` ih sprema
  kao fini dio; `save` tada izreže Parakeetove riječi iz preklopljenog grubog retka. Na kraju
  `corrected_by_fine` čita „grubo", što je sada sam fini dio. Gube se interpunkcija, velika slova i
  rečenice za svaki raspon koji je imao sačuvan dio.
- **Povezane finese:** TR-7 (poravnanje i `styled`), TR-8 (brzi ne prepisuje fini), TR-10 (`PART_ENGINE`).
- **Plan:** za Best ne spremati dijelove; ili ih spremati kao grube pod `PART_ENGINE` i ispravljati po
  bloku prije spremanja. Odluka D-11 (trebaju li fini dijelovi biti vidljivi tijekom rada).
- **Uvjet verifikacije:** Best na klipu od 2 min s gotovim grubim prijepisom; interpunkcija prvih 30 s
  ista prije i poslije.

### C-K3 · KRITIČNO · Povijest oznaka zapisana pod krivim klipom

- **Status:** PROVJERENO čitanjem logike (`held_from` i `last_taken` nisu vezani za klip); nije pokrenuto.
- **Lokacija:** `qnc-source-timeline/src/zoom.rs:88-97,172-189` (`view`, `keep_history`).
- **Problem:** uzeti IN na klipu A, kliknuti klip B. Kad player potvrdi B, `keep_history` vidi prijelaz
  „uzeto → pušteno" s `held_from` klipa A i zapiše redak `clip_marks` i commit dnevnika za B sa slikama
  klipa A. I rez, označavanje riječi i otvaranje izjave uz uzetu oznaku bilježe se kao Spremi.
- **Povezane finese:** UI-10 (zoom ostaje otvoren), DB-9.
- **Plan:** uz `held_from` pamtiti šifru klipa; ako se razlikuje od trenutnog ili zoom nije uključen,
  poništiti stanje bez upisa.
- **Uvjet verifikacije:** test na `SourceZoom` s dva klipa; uživo Ctrl+I na A, klik na B, `public_clip_marks`
  nema novi redak za B.

### C-V1 · VISOKO · Neuspjela snimka trajno blokira ponovno snimanje tog bloka

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-voice-record/src/lib.rs:196-205`; `qnc-voice-take/src/lib.rs:193-194,224-232`.
- **Problem:** sirova datoteka `<ime>_recording_<n>.wav` ostaje neprazna kad nešto padne nakon njezina
  stvaranja (tok se ne otvori, upis padne, ffmpeg nedostaje, pun disk, odbijen upis u bazu). Broj `n` je
  zadnji broj snimke plus 1, pa sljedeći pokušaj dobije isto ime, `create_new` vrati „postoji", a brisati
  se ne smije. Novinar ne može ponovno snimiti taj OFF. Disk je gotovo pun, pa je to vjerojatno.
- **Povezane finese:** SC-1, SC-3, SC-4, DB-20.
- **Plan:** sirovo ime birati probom slobodnog broja (prvo koje ne postoji ili je prazno), ili vremenskim
  pečatom kao datoteka sesije.
- **Uvjet verifikacije:** katalog dekodera usmjeriti na nepostojeći ffmpeg, snimiti drugu snimku, vratiti
  ffmpeg, snimiti ponovno; snimka uspijeva.

### C-V2 · VISOKO · Djelomična čitanja ostavljaju datoteke bez retka i tiho se prepisuju

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-voice-take/src/lib.rs:82,227-231`; `qnc-script/src/lib.rs:808`.
- **Problem:** skupljanje rezultata staje na prvom neuspjelom čitanju; ranije datoteke `_T<n>` postoje, a
  nisu u bazi, pa ih sljedeći uspjeli pokušaj prepiše. Objava u katalog ide prije upisa u bazu.
- **Povezane finese:** SC-4, SC-5, SC-9.
- **Plan:** vratiti ishod po čitanju i upisati uspjela; objavu u katalog staviti u isti upis kao snimku.
- **Uvjet verifikacije:** snimka s tri pritiska i prekinutim ffmpegom na drugom čitanju; prvo čitanje je
  u bazi.

### C-V3 · VISOKO · Greška toka tijekom snimanja se proguta

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-voice-record/src/lib.rs:212-214`.
- **Problem:** iskopčan mikrofon zaustavi povratne pozive, a petlja čeka. Sučelje pokazuje „snima se" sa
  zamrznutim brojačem; snimka završi kratka bez greške.
- **Povezane finese:** SC-2, SC-3.
- **Plan:** zastavica neuspjeha u rukovatelju greške; petlja izlazi i vraća grešku nakon dovršenog
  zaglavlja.
- **Uvjet verifikacije:** iskopčati USB mikrofon tijekom snimke; poruka greške.

### C-V4 · VISOKO · Forme otvorene iz prozora uvoza gase se s trayem

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-wizard-open/src/lib.rs:30`; `qnc-process-job/src/lib.rs:32`;
  `apps/qnc-ai-tray/src/main.rs:194,201,471-474,606`.
- **Problem:** forma koju Breaking news otvori (AI Media Assist) je u jobu traya, pa je „Zaustavi sve",
  izlaz ili pad traya gase; broji se i kao „pozadinski rad". Ista forma otvorena iz izbornika traya je
  izvan joba.
- **Povezane finese:** WK-17, WK-22.
- **Plan:** odluka D-12. Ako forme trebaju preživjeti: dopustiti izlazak iz joba za forme, ili neka prozor
  zatraži da ih otvori tray.
- **Uvjet verifikacije:** Breaking news otvori formu, zatim Zaustavi sve; forma ostaje.

### C-V5 · VISOKO · Izlaz iz traya ne čeka brisanje baze koje je u tijeku

- **Status:** PROVJERENO za granu izlaza (`TrayEvent::Menu(QUIT)` vraća kad je `work()==0`).
- **Lokacija:** `apps/qnc-ai-tray/src/main.rs:241-244`.
- **Problem:** obični izlaz ne gleda `deleting` ni `to_delete`. Nit brisanja umire usred posla i ostavlja
  bazu napola obrisanu i trajno u zatvaranju (B-V8). Isti je kvar već jednom popravljan za drugu granu.
- **Povezane finese:** WK-16.
- **Plan:** ako brisanje traje, postaviti „izađi kad se obriše" i obavijestiti.
- **Uvjet verifikacije:** Obriši bazu, odmah Izlaz; u logu je „base deleted" prije izlaza.

### C-V6 · VISOKO · Jedan odustali klip sprječava „Gotovo", pa se indeks kartice ne zapiše

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-work-progress/src/lib.rs:58`; `apps/qnc-ai-card-ingest/src/main.rs:262-272`.
- **Problem:** odustali klipovi se nikad ne broje kao gotovi, pa baza ne dosegne `Done`: nema indeksa
  kartice, mjerenja ni dolaska prozora naprijed.
- **Povezane finese:** WK-9, WK-10, WK-11.
- **Plan:** odluka D-13. Preporuka: indeks kartice pisati kad je uvoz gotov, ne na `Done`; odustale
  prikazati kao „završeno s greškama".
- **Uvjet verifikacije:** klip s neispravnim zvukom; baza završava i ima indeks.

### C-V7 · VISOKO · Neuspjelo čitanje aktivnog projekta zatvara prozor uvoza

- **Status:** IZ ČITANJA; učestalost NEPROVJERENO.
- **Lokacija:** `qnc-card-ingest/src/lib.rs:225-237`.
- **Problem:** greška čitanja postaje `None`, a „drukčije od baze" šalje `left: true`. Prolazna zauzetost
  baze zatvori prozor, tijekom Selecta ga i napusti.
- **Povezane finese:** WK-7, DB-25.
- **Plan:** `None` je „nepoznato"; napustiti samo na drugi projekt ili zatvaranje.
- **Uvjet verifikacije:** kratko zaključati registar tijekom uvoza; prozor ostaje.

### C-V8 · VISOKO · Baza kao izvor pada na provjeri serijskog broja

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-ingest-select/src/selection_config.rs:99,108,131`; `qnc-dir-browser/src/lib.rs:24-26`;
  `qnc-source-bindings/src/lib.rs:300`; `qnc-ingest-application/src/settings.rs:111`, `poll.rs:52-54`.
- **Problem:** šifra baze uspoređuje se sa serijskim brojem diska, pa čitač, tok medija i lokalni put
  vraćaju „serijski promijenjen" za izvore `project-*`. U formi Uvezi na bazi ne pokrene Select, ishod se
  odbaci, a oznake priče ostaju spremne za automatski uvoz sljedećeg, nepovezanog Selecta.
- **Povezane finese:** IN-3, IN-4.
- **Plan:** odluka D-2 (identitet baze kao izvora). Preporuka: preskočiti provjeru serijskog za
  `project-`; pokazati ishod pokretanja Selecta; očistiti oznake pri neuspjehu.
- **Uvjet verifikacije:** Select baze s taba Baze; u logu `select_started`.

### C-V9 · VISOKO · Export se ne može prekinuti; prerender se vrti na jedinici koja odmah pada

- **Status:** IZ ČITANJA.
- **Lokacija:** `tools/qnc-export/src/main.rs:648`; `qnc-export-launch/src/lib.rs:63-76`;
  `tools/qnc-prerender/src/main.rs:79-113,165-189,268-271`; `qnc-prerender-launch/src/lib.rs:57-69`.
- **Problem:** export renderira s novom zastavicom koju nitko ne postavlja i nadživi formu. Prerender
  nikad ne završi kad jedinica pada odmah (isprepleteni izlaz pogađa svaku jedinicu): čita cijelu priču
  svake 2 s zauvijek. Najam se uzima tek nakon čitanja priče i probe enkodera, pa buđenja u tom prozoru
  pokreću dodatne procese.
- **Povezane finese:** RN-15, RN-16.
- **Plan:** držati dijete exporta i prekinuti ga na zastavicu (odluka D-14); ne obnavljati mirovanje za
  jedinicu koja je već pala i izaći odmah za isprepleteni izlaz; najam uzeti prije čitanja priče.
- **Uvjet verifikacije:** projekt s isprepletenim exportom; prerender izlazi; drugi proces se ne pokreće.

### C-V10 · VISOKO · Sadržaj kadrova pamti prolazne greške kao trajan ishod

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-shot-content-run/src/lib.rs:54,158-161,174`.
- **Problem:** svaka greška pogleda (pun disk, pad plug-ina, AI server nedostupan) sprema se kao sadržaj s
  greškom i klip se više ne gleda do nove verzije sadržaja. Analiza kadrova ponavlja, sadržaj ne.
- **Povezane finese:** TR-16.
- **Plan:** retke s greškom ne ubrajati u pogledane, osim dviju determinističkih (nema dijelova, kodek se
  ne čita).
- **Uvjet verifikacije:** prekinuti SigLIP usred rada, pokrenuti radnika; klip se gleda ponovno.

### C-V11 · VISOKO · AI server: bez roka prije provjere i bez ograničenja veza

- **Status:** IZ ČITANJA.
- **Lokacija:** `tools/qnc-ai-server/src/main.rs:72-84`; `qnc-ai-tls`.
- **Problem:** prihvaćena veza nema rok čitanja tijekom rukovanja ni prve linije; nit po vezi. Bilo koje
  računalo na mreži može držati niti bez kraja; nakon provjere svaka veza pokreće model od više gigabajta
  bez granice.
- **Povezane finese:** TR-19.
- **Plan:** rok čitanja i pisanja 10 s prije rukovanja; brojač istodobnih klijenata i programa. Model
  prijetnje je odluka D-15.
- **Uvjet verifikacije:** tisuću besposlenih veza; broj niti se vraća.

### C-V12 · VISOKO · Korak popisa s media poola ponavlja se na mreži izjava; klik na prekrivni prozor fokusira panel ispod

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-panel-focus/src/lib.rs:176-186,222`; `qnc-editorial-blocks/src/lib.rs:57-59,137`;
  `qnc-media-card/src/lib.rs:627-634`; `qnc-board/src/lib.rs:482-487`.
- **Problem:** (1) Enter ili strelica na poolu ostaje „zadnji korak"; kad tipkovnica stigne na Izjave, ta
  mreža ga primijeni i otvori izjavu. (2) Klik na dio zooma, povijesti ili pitanja koji nije gumb daje
  `focus_panel` za panel ispod, što odbaci uzeti nacrt segmenata ili zatvori povećani slot.
- **Povezane finese:** UI-16, UI-17, ST-14.
- **Plan:** (1) korak filtrirati po panelu na kojem je napravljen; (2) zanemariti klik kad sloj pod
  pokazivačem nije sloj ploče.
- **Uvjet verifikacije:** Enter na kartici poola pa Alt+desno na Izjave ne otvara izjavu; klik na traku
  zooma ne daje zapis `story-leave … dropped`.

### C-V13 · VISOKO · Ishod finog podešavanja izjave briše IN/OUT i prikaz izjave

- **Status:** IZ ČITANJA.
- **Lokacija:** `qnc-editorial-application/src/lib.rs:398-408` (`short_saved`).
- **Problem:** `Saved` razlikuje samo „dio". Ishod skraćenja ide putem nove izjave: brišu se oznake,
  izjava se prestaje prikazivati. Enter na podešenoj izjavi sruši prozor 1/13; drugo podešavanje traži
  ponovni klik na karticu.
- **Povezane finese:** UI-10, UI-25.
- **Plan:** odluka D-16. Preporuka: vrsta ishoda (nova, dio, skraćenje); za skraćenje samo ponovno čitanje.
- **Uvjet verifikacije:** otvoriti izjavu, Ctrl+O, strelice, Enter; izjava ostaje prikazana sa svojim
  IN/OUT-om.

### C — SREDNJE

| Oznaka | Lokacija | Problem | Povezane finese | Plan | Uvjet verifikacije |
|---|---|---|---|---|---|
| C-S1 | `qnc-mxf-sound/src/lib.rs:54-55`; `qnc-mxf-index/src/lib.rs:100-210`; `qnc-mp4-sound/src/lib.rs:109,300,380`; `qnc-media-readahead/src/lib.rs:312-314` | Neprovjerena aritmetika i duljine iz datoteke s kartice: alokacija gigabajta, omatanje, panika na odrezanom bloku (u `extern "C"`, pa prekid procesa). | RN-22, RN-23 | Granica duljine (256 MB), provjereno zbrajanje, greška umjesto panike. | Testovi s izrađenim neispravnim datotekama. |
| C-S2 | `qnc-parakeet-onnx/src/lib.rs:153,198`; `qnc-speech-vad/src/lib.rs:70`; `qnc-program-render/src/lib.rs:444-458`; `qnc-smooth-joins/src/lib.rs:46`; `render.rs:84,165`; `output.rs:648` | Panike na podacima u radu (nepodudaran model i rječnik, nula kanala, `to_frame − 1` na nuli, prazan popis načina). | RN-14, TR-13 | Provjere duljine koje vraćaju grešku; zasićeno oduzimanje. | Jedinični testovi rubnih vrijednosti. |
| C-S3 | `qnc-subsegment-edit/src/lib.rs:550,942-950` | Enter pri pomaku dijela indeksira susjede bez lokalne granice; nacrt slipa može se omotati u golemu sliku. NEPROVJERENO redoslijed s `forget_parts_gone`. | ST-19, ST-20, ST-21 | Lokalna provjera indeksa; zasićeno zbrajanje. | Test s pomakom dijela 2 uz dva dijela. |
| C-S4 | `qnc-program-segments/src/slot_move.rs:229-232`, `marker_edit.rs:118-123`, `refresh.rs:69-74` | Nacrt drži apsolutne slike iz trenutka uzimanja; ako drugi proces u međuvremenu pomakne slot, Enter zapiše krivi pomak (baza štiti od kvara, ali pomak je pogrešan i stvaran korak Unda). | ST-3, ST-4, ST-14 | Pri čitanju odbaciti nacrt (s porukom) kad se spremljena slika uzetog razlikuje od osnove. | Test: uzeti slot, primijeniti čitanje s pomaknutim markerima, Enter ne šalje `MoveSlot`. |
| C-S5 | `qnc-program-segments/src/confirm.rs:227-234` | Izlazak iz panela ne pušta slip, zvuk dijela ni dio reza; kasnija strelica ide starom slipu. | ST-14, ST-15 | Pozvati zajedničko puštanje svih nacrta. | Test izlaska s uzetim slipom. |
| C-S6 | `qnc-program-playlist/src/window.rs:25-35` | Prozor playliste pomiče raspon na nulu, a fadeove i rampe ostavlja u apsolutnim slikama; zvučna podloga Synca računa fadeove na krivim slikama. NEPROVJERENO kako ih player računa. | RN-5, RN-6 | Odluka D-17; inače pomaknuti tri raspona. | Test prozora preko križanja A1. |
| C-S7 | `qnc-export-choice/src/lib.rs:182` | Zamjenski tab koristi `options[2]`, što je nakon dodavanja cue sheeta Cue, ne Original; NTSC priča otvara se na PAL tabu. | — | Tražiti Original po vrsti. | Test s pričom 29,97 i nedostupnim zadanim. |
| C-S8 | `qnc-keyframe-jump/src/lib.rs:30,38`; `qnc-keyframe-nav/src/lib.rs:115-120` | Skok se prepiše prije nego što traženje pristane, pa odgovor ode krivoj radnji; „nije intra" se pamti cijelu sesiju. | — | Postaviti tek kad zahtjev uspije; ne pamtiti rub klipa. | Test s dva brza skoka. |
| C-S9 | `qnc-card-eject/src/lib.rs:116-156` | Izbacivanje javlja neuspjeh nakon što je medij izašao; izbacivanje nadređenog uređaja može ukloniti drugu karticu u čitaču. NEPROVJERENO na hardveru. | WK-18, WK-20 | Razlikovati „medij vani, uređaj nije"; odluka D-18. | Čitač s dva utora. |
| C-S10 | `qnc-tray/src/windows.rs:217-287`, `alert.rs:70-124` | Nema obrade `TaskbarCreated` (ikona nestane nakon ponovnog pokretanja Explorera); dvije poruke istog ključa ostanu obje. | WK-13, WK-14 | Ponovno dodati ikonu na poruku; registrirati prije niti. | Ponovno pokrenuti Explorer. |
| C-S11 | `qnc-background-jobs/src/lib.rs:289-297`; radnik `run.rs:100,366,412,424,460` | Neuspjelo pokretanje niti isprazni red; pad radnika nitko ne oporavi (najam ostaje svjež, trake stoje). | WK-2, WK-9 | Vratiti klip u red; nit napretka budi radnika kad ima posla i najam je star. | Prekinuti radnika; nastavlja se sam. |
| C-S12 | `%TEMP%` mape radnika; `qnc-dev-diagnostics/src/lib.rs:568-587,672` | Privremene mape ostaju nakon prekida (redovan put zaustavljanja); logovi rastu bez rotacije i datoteka se otvara po retku. | — | Čišćenje vlastitih mapa mrtvih procesa pri pokretanju; rotacija; držati datoteku otvorenom. | Veličina `%TEMP%` i logova nakon tjedna. |
| C-S13 | `qnc-ai-pack` `main.rs:290-305`; `qnc-ai-tls` `:52`; `qnc-cue-sheet/src/lib.rs:266`; `qnc-script-export/src/review.rs:107-109` | Putovi iz manifesta paketa bez provjere `..`; ključ servera sa zadanim dozvolama; dva mjesta HTML-a bez izbjegavanja. | TR-19, SC-12 | Odbiti sastavnice puta koje nisu obične; suziti dozvole; zastavica umjesto prepoznavanja teksta. | Izrađeni paket ne piše izvan mape. |
| C-S14 | `qnc-export-templates/src/lib.rs:93,187`; `qnc-tray-mode/src/lib.rs:132,171`; `qnc-voice-clip/src/lib.rs:87` | Postavke i klip pišu se izravno; čitač svake 2 s može vidjeti odrezanu datoteku; pun disk ostavlja odrezan MXF koji katalog vodi kao cijeli. | SC-5 | Privremena datoteka i zamjena gdje mapa to dopušta; usporedba veličine nakon kopije. | Prekid tijekom upisa ne ostavlja neispravnu datoteku. |
| C-S15 | Dug i mrtav kod | `StartAsk` i `qnc-wizard-flow` bez korisnika; dvostruki satovi `m:ss`; oko 131 ručno otvaranje SQLitea i 173 ručna pokretanja niti; `docs/07` i `docs/11` ne postoje; `AGENTS.md` odjeljak 4 zastario; `docs/zoom-skeleton.md` [C] zastario. | — | Ukloniti mrtvo; zajednički pomoćnici; uskladiti dokumente. | Conformance ispod 16. |

Ostalo iste težine: prijepis S2–S5, S14–S15 (tihi gubitak utrke, neuspjeli fini rasponi se ne ponavljaju,
dijelovi neuspjelog rada ostaju vidljivi, cijeli broj slika u sekundi kao jedinica vremena); ingest S1–S3,
S8–S9, S12–S14 (zamjensko listanje prati spojnice, jedno ime koje nije UTF-8 ruši listanje, prolazna greška
čitača izgleda kao vađenje kartice, samo prva kartica među podmapama, zastala datoteka u Incomingu se uveze
nakon 10 s); scenarij S3, S5, S6, S9 (čekanje niti snimanja na niti sučelja, čitanje koje piše pada na
bazi, zaglavlje „spremljeno" prije uspjeha, gubitak prijeloma redaka u HTML-u); Sony `read_index` u kojem
jedan neobičan materijal odbija cijelu karticu (NEPROVJERENO na stvarnim karticama); trajan sukob pri
slaganju metapodataka.

---

## D. Odluke korisnika (2026-11-29)

Odgovori korisnika na pitanja iz Koraka 0. Gdje stavka u poglavljima A–C kaže „ovisi o odluci D-x", vrijedi
ono što piše ovdje. Odluke koje mijenjaju ponašanje izvođač najprije upisuje u `AGENTS.md` 3a, pa tek onda
mijenja kod (pravilo repozitorija). Ovaj dokument `AGENTS.md` nije dirao.

### D.1 Odlučeno

| # | Odluka korisnika | Posljedica za plan |
|---|---|---|
| D-1 | Jedan projekt smije kopirati s više kartica. | **B-K1:** šifra izvora kao prva mapa ispod `original` i `proxy`. |
| D-2 | Izvori bez serijskog broja (Incoming, mapa mrežnog čitača, baza kao izvor) su dopušteni; pravilo ide u **zasebnu kocku za te iznimke**. | **B-K2, C-V8:** nova kocka (radno ime `qnc-source-identity`) jedina odlučuje koji izvor smije bez serijskog i kako se uspoređuje; `selection_config`, `dir-browser` i radnik pitaju nju. |
| D-3 | Baza projekta je uvijek WAL. | **B-K4:** `copy_tables` ne mijenja način baze koja je WAL. |
| D-4 | Izmjena i njezin commit dnevnika zapisuju se zajedno. | **B-V1:** jedna transakcija posrednika oko upisa i commita. |
| D-5 | Izjave kopirane iz baze kartice su prvi commit povijesti projekta. | **B-V4:** kopija izjava ide kroz vlasnika tablice (ili zapisuje commit), ne golim `INSERT`-om. |
| D-6 | „Samo vlasnik vraća projekt" je pravilo sučelja. | **B-V5 se ne izvodi.** Ostaje kako jest; u `AGENTS.md` 3a dopisati da je pravilo na razini sučelja. |
| D-7 | Povijest nestaje kad se projekt obriše. Koliko se povijest čuva je **stavka u Postavkama s izborom**. | **B-S2:** indeks odmah; nova postavka zadržavanja (npr. zauvijek / zadnjih N dana) i čišćenje po njoj. |
| D-8 | „Zaustavi sve, pa Obriši" briše samo nedovršene baze. | **C-K1** prema preporuci. |
| D-9 | Ponašanje pri gubitku zvučnog uređaja je **izbor u Postavkama** (stati s greškom / nastaviti samo sa slikom). | **A-V1:** razdvojiti „uređaj pao" od podbačaja; nova postavka korisnika. |
| D-11 | Rezultat finog (hrvatskog) prolaza vidi se tek kad je gotov. | **C-K2:** za Best se dijelovi ne spremaju. |
| D-12 | Forme otvorene nakon ingesta preživljavaju „Zaustavi sve" i izlaz iz traya. Tray treba biti stalan; **svako isključivanje traya traži potvrdu**. | **C-V4:** forme izvan joba traya. Novo: Izlaz uvijek pita (i kad nema rada). |
| D-13 | Baza s odustalim klipovima doseže „Gotovo", prikazano kao završeno s greškama. | **C-V6** prema preporuci. |
| D-14a | Export nastavlja i nakon zatvaranja forme, kao pozadinski radnik; kad završi šalje info poruku. | **C-V9:** bez prekida pri zatvaranju forme; dodati obavijest o kraju (uspjeh ili greška) i zaštitu od visenja (A-V5). |
| D-14b | Uz isprepleteni export Express i preview moraju biti brzi. | **C-V9:** prerender za isprepleteni izlaz radi međukorake (FFV1) umjesto da pada na svakoj jedinici. |
| D-16 | Nakon Entera na podešenoj izjavi prikaz se čisti kao kod nove. Ponovna aktivacija: **Ctrl+klik** na karticu izjave; **Esc** vraća u neaktivno stanje. | **C-V13:** ponašanje čišćenja ostaje; dodati Ctrl+klik i Esc (radnje u katalogu tipki i karti miša). |
| D-17 | Ako je ton sređivan, to ostaje zapamćeno. | **C-S6:** zvučna podloga Synca nosi križanja i krivulje A1; prozor playliste pomiče fadeove i rampe zajedno s rasponom. |
| D-18 | Svaka kartica je zaseban proces. | **C-S9:** izbacivanje jedne kartice ne smije ukloniti nadređeni uređaj dok je u njemu druga kartica. |
| P-7 | Neuspjeli ffprobe: tri pokušaja, zatim tražiti potvrdu korisnika. | **IN-10 se mijenja** (dosad: ponavljanje bez kraja): brojač pokušaja po klipu u bazi, nakon trećeg pitanje. Test `failed_probe_is_durable_and_never_retried` prepisati na to pravilo. |
| P-19 | Najkraći kadar i razmak u analizi kadrova zadaju se u sekundama. | `qnc-shot-content-run` `SHORTEST_GAP`, `SHORTEST_SHOT`: sekunde puta stopa klipa. |
| R1 | Je li A1 Storyja zaključan je **izbor u Postavkama**. | Nova postavka; kad je zaključan, spoj segmenata, `RollJoin`, J/L spoja, `TrimSegment` i slip rade samo u S-Storyju. Provjera u vlasniku tablice (`qnc-program-db`), ne samo u pogledu. |
| R2 | Model slota potvrđen: slot je prostor između dva M markera; M je alias za OUT/IN. Tri podešavanja: **IN ili OUT** mijenja duljinu slota; **M** produljuje ili skraćuje sebe i susjedni klip; **cijeli slot** pomiče oba markera u smjeru pomaka. | Kod to već radi (ST-3, ST-4). Otvoreno ostaje samo tko upija razliku (D.2, točka 1). |
| R4 | Delete briše izabrano. | Kod ostaje (`delete.rs`). Pravilo 3a „Delete briše samo uzeto" prepisati: briše izabrano ili uzeto. |
| R5 | Backspace uz izabrani objekt je dio povijesti tog objekta. | Kod ostaje (undo izabranog). Pravilo 3a dopuniti. Vrijedi i **B-V9** (duljina segmenta pri vraćanju). |
| R6 | Sprema li lijevi klik uz uzeto kao Enter je **izbor u Postavkama** (korisnici rade mišem ili tipkovnicom). | Nova postavka korisnika; `qnc-source-timeline` čita je na jednom mjestu. Ista postavka kaže sprema li se povučena oznaka pri puštanju. |
| P-26 | Undo uz uzetu oznaku vraća samo tu oznaku. | `qnc-source-panel` `undo_object` vraća samo ishodište uzete oznake; Esc i dalje vraća oba. Test `undo_puts_only_the_taken_mark_back_where_it_was` je ispravan. |
| P-28 | Strelica pomiče jednu sliku. | Kod ostaje (jedan korak po pritisku). |
| P-31 | Bez podataka zaglavlja nema projekta; bez projekta nema MA Scripta. | MA Script na bazi kartice pokazuje samo obrazac zaglavlja; čitanje scenarija ne pokušava pisati profil u bazu (scenarij S5). |
| P-33 | Rez, Smooth i Blic trebaju biti stanje M markera, postavljeno naknadno. | Novi posao (D.3, točka 9). |

### D.2 Prijedlozi koje je korisnik prihvatio (2026-11-29)

Korisnik: „prihvaćam predloženo". Točke 1–7 su time odluke; gdje piše „Prijedlog", čitati „Odlučeno".
Točka 8 ostaje tehnička provjera izvođača.

**Dopuna korisnika uz točku 2 (zoom):** zoom treba imati mogućnosti koje ima timeline u profesionalnom
softveru za montažu (ripple, roll, slip, slide, J/L slike i tona, razina tona), ali bez biranja alata kao
u tim programima: alati su dio sučelja zooma. Što se radi određuje ono na što se klikne u zoomu (slika
IN ili OUT, traka M, traka slota, traka tona, linija razine), ne prethodno izabran alat. To je smjer za
sve izmjene zooma i ulazi u `AGENTS.md` 3a („Model reza i zoom") prije koda. Stanje danas: rub slota
(ripple), M (roll), J/L slike i tona i slip postoje u kodu; pomak cijelog slota i linija razine nemaju
oblik tri prozora (točka 2); slide postoji samo u složenoj izjavi (`qnc-subsegment-edit`).

1. **Tko upija razliku kad IN ili OUT promijeni duljinu slota** (program je nepromjenjive duljine). Kod: prvi
   prazan slot iza, inače zadnji. Pravilo 3a: zadnji. Prijedlog: zadržati kod i tako prepisati pravilo.
2. **Zoom slota pomaknutog cijelog i linije razine** (pitanje 22, korisnik traži prijedlog). Prijedlog bez
   nove postavke: uvijek tri prozora. Pomaknut slot: lijevo IN slota, u sredini player, desno OUT slota,
   oba ruba crvena. Linija razine: zoom ostaje na slotu kojem linija pripada, player u sredini; slike se ne
   mijenjaju, miče se samo linija na traci tona.
3. **Tipke za izbor panela** (pitanje 27). Korisnik ne želi Alt/Tab. Prijedlog: izravan poziv panela
   funkcijskim tipkama (F2 pool, F3 monitor, F4 prijepis, F5 izjave, F6 source timeline, F7 segmenti;
   F1 ostaje pomoć), uz Ctrl+Shift+strelice za panel u smjeru. Enter bez uzetog tada ne radi ništa.
   Čeka potvrdu tipki.
4. **Stanje u egui memoriji** (pitanje 30, korisnik traži model). Prijedlog: nova kocka rasporeda forme koja
   po korisniku i formi čuva veličine panela, otvoreni tab i položaj prozora zooma u
   `data/users/<korisnik>/` (preživljava ponovno pokretanje); fokus kartice seli u kocku fokusa
   (`qnc-focus-walk`); u egui memoriji ostaju samo prolazne zastavice jednog povlačenja.
5. **Sirove snimke `_recording_<n>.wav`** (pitanje 32 nije odgovoreno izravno). Prijedlog: isprazniti nakon
   uspješnog rezanja i upisa svih čitanja.
6. **AI server:** koliko računala smije raditi odjednom. Prijedlog: mala čvrsta granica (npr. 4) uz rok
   prije provjere (**C-V11**).
7. **Cue sheet:** šifre `offovi` i `standup` iz profila scenarija. Prijedlog: da.
8. **Veza playera** (A-V2). Odlučeno 2026-11-29: korisnik prihvaća bolje rješenje, dakle trajnu vezu
   umjesto nove veze po zahtjevu. Uvjet: finesa PL-20 ostaje (spojnica u blokirajućem načinu, rok zahtjeva
   2 s), a svaki odgovor mora biti vezan uz svoj zahtjev (broj zahtjeva u okviru), jer je raniji kvar bio
   odgovor pripisan krivom zahtjevu. Ako se veza prekine, klijent je otvara ponovno i ne ponavlja naredbu.

### D.3 Novi posao koji proizlazi iz odluka

Ovo nisu popravci grešaka nego dopune. Rade se nakon kritičnih i visokih stavki.

| # | Posao | Gdje |
|---|---|---|
| 1 | Kocka identiteta izvora bez serijskog broja (D-2). | nova kocka; `qnc-ingest-select`, `qnc-dir-browser`, `qnc-source-bindings`, radnik uvoza |
| 2 | Izlaz iz traya uvijek traži potvrdu (D-12). | `apps/qnc-ai-tray`, `qnc-tray` |
| 3 | Probe: tri pokušaja pa pitanje (P-7). | `qnc-record-probe`, `qnc-ingest-select`, `qnc-content-store` |
| 4 | Postavke: zadržavanje povijesti (D-7), gubitak zvučnog uređaja (D-9), A1 Storyja zaključan (R1), klik sprema kao Enter (R6). Svaka je svoja grupa ili redak kroz `qnc-settings-block`. | `qnc-settings-board`, `qnc-user-settings`, nove male kocke pogleda |
| 5 | Obavijest o kraju exporta (D-14a). | `qnc-export-launch`, `tools/qnc-export`, `qnc-notice` ili tray |
| 6 | Međukoraci prerendera za isprepleteni izlaz (D-14b). | `tools/qnc-prerender`, `qnc-program-render` |
| 7 | Ctrl+klik aktivira izjavu, Esc je vraća u neaktivno (D-16). | `qnc-virtual-short-cards`, `qnc-panel-focus`, katalog tipki, `contracts/input/mouse.json` |
| 8 | Kocka rasporeda forme (D.2, točka 4), nakon potvrde. | nova kocka; `qnc-editorial-blocks`, `qnc-right-panel`, `qnc-trim-overlay`, `qnc-media-card` |
| 9 | Vrsta spoja (Rez, Smooth, Blic) kao svojstvo M markera (P-33). Danas je u dijelu složene izjave (`virtual_shot_parts.join_kind`) i u dijelu bloka scenarija; Blic se u scenariju gubi. | `qnc-program-db` (marker), `qnc-virtual-shots`, `qnc-script-db`, `qnc-program-playlist` |
| 11 | Zoom s alatima u sučelju (dopuna uz D.2, točka 2): popis radnji profesionalnog timelinea koje zoom mora imati, mjesto klika za svaku, i što nedostaje (slide u Storyju, tri prozora za pomak slota i liniju razine). Najprije pravilo u 3a i `docs/zoom-skeleton.md`, zatim kod. | `qnc-program-view` (`edit_stills`), `qnc-trim-overlay`, `qnc-program-segments`, `qnc-source-timeline` (`zoom.rs`), `qnc-subsegment-edit` |
| 10 | Smjer razvoja, izvan stabilizacije: MA Script radi samo s tekstom (OFF, izjave, ispravke urednika i lektora); MA Audio čita, snima i uređuje OFF, s karaoke prikazom teksta za čitanje. | `apps/qnc-ma-script`, `apps/qnc-ma-audio`, `qnc-script`, `qnc-voice-*` |

---

## E. Poznati testovi koji padaju

| Test | Uzrok (iz čitanja) | Što učiniti |
|---|---|---|
| `qnc-source-panel` `undo_puts_only_the_taken_mark_back_where_it_was` | `remember` od 20. 11. pamti oba ishodišta, a `back_to_origin` vraća oba; test očekuje povrat samo uzete oznake. Test je stariji od pravila. | Odlučeno (P-26): samo uzetu. Test je ispravan; `undo_object` dobiva vlastiti put koji vraća samo ishodište uzete oznake, Esc i dalje vraća oba. |
| `qnc-ingest-select` `failed_probe_is_durable_and_never_retried` | Test je zastario: `qnc-record-probe` namjerno vodi neuspjeh ffprobea kao prekid koji se ponavlja (IN-10). | Odlučeno (P-7): tri pokušaja, zatim potvrda korisnika. Izvesti brojač, pa prepisati test na to pravilo. |
| `qnc-ingest-import-worker` `without_a_lease_and_without_its_executable_launching_says_so` | `beside_application` traži u mapi testa i iznad nje; nakon release gradnje radnik postoji, pokretanje uspije i test pokrene pravog radnika s korijenom „unused". | Testu dati praznu mapu programa; test ne smije pokrenuti stvarni program. |
| `qnc-ingest-import-worker`, drugi (vjerojatno `a_cancelled_import_copies_nothing`) | NEPROVJERENO: tvrdi englesku riječ „interrupted", a tekst dolazi na jeziku računala. | Usporediti šifru rječnika, ne tekst. |

## F. Predloženi redoslijed

1. **Podaci:** B-K1, C-K1, B-K2, C-K2, C-K3, B-K3, B-K4, A-K1. Svaki je mali i lokalan; odluke D-1, D-2,
   D-8 i D-11 su donesene. B-K2 se izvodi kao nova kocka identiteta izvora (D.3, točka 1).
2. **Zastoji i visenje:** A-V5, A-V2, A-V3, A-V11, A-V12, A-V13, C-V9.
3. **Dnevnik:** B-V2, B-V1, B-V3, B-V4 (redom; B-V1 mijenja granicu transakcije na kojoj leže ostali).
4. **Tray i radnik:** B-V8, C-V5, C-V4, C-V6, C-V7, A-V10, A-V7.
5. **Glas:** C-V1, C-V2, C-V3.
6. **Pravila 3a prema odlukama (D.1: R1, R2, R4, R5, R6, P-26, P-31):** najprije pravilo u `AGENTS.md`,
   zatim kod.
7. **SREDNJE**, uz testove iz poglavlja E.
8. **Novi posao iz odluka (D.3)** i otvorene točke D.2 nakon potvrde korisnika.
