# QNC-AI: arhitektura rekonstruirana iz koda

Stanje: grana `claude/agitated-agnesi-fa4d28`, commit `5c93145`, 2026-11-29.

**Kako je dokument nastao.** Repozitorij ima oko 407 kocki u `crates/`, 16 programa u `apps/`, 28 alata u
`tools/` i oko 224 000 redaka Rusta. Čitan je po podsustavima (player, dekodiranje i render, SQLite, model
montaže, source timeline i sučelje, ingest, pozadinski radnik i tray, prijepis i AI, scenarij i glas). Ništa
nije građeno ni pokretano: sve tvrdnje su iz čitanja koda.

**Pouzdanost tvrdnji.**
- Jezgre podsustava pročitane su u cijelosti (popis u poglavlju 5).
- Dio kocki je pročitan djelomično ili samo pretražen; za njih izostanak nalaza ne znači da su čiste.
- Putanje i brojevi redaka vrijede za gore navedeni commit. Putanje bez prefiksa su ispod `crates/`.
- Namjera („zašto") uzeta je iz komentara u kodu i iz `AGENTS.md` odjeljak 3a (pravila ponašanja). Gdje
  kod i pravilo govore različito, to je navedeno u poglavlju 6, a ne proglašeno greškom.

---

## 1. Ideja i filozofija

### 1.1 Što aplikacija rješava

QNC-AI je alat za brzu montažu televizijskog priloga. Novinar ubaci karticu kamere, a aplikacija ga vodi do
gotovog priloga: uvoz materijala, prijepis govora, izbor izjava, pisanje scenarija, snimanje OFF-a, slaganje
priče, pokrivanje, export datoteke ili XML-a i cue sheet za režiju. Namjena je redakcija vijesti: kratki
rokovi, laptop, materijal s profesionalnih kamera (Sony XAVC/XDCAM, MXF, MP4).

### 1.2 Kako se koristi (tok rada)

1. **Tray** (`apps/qnc-ai-tray`) radi u pozadini. Prepozna karticu poznate kamere, otkaže AutoPlay Windowsa
   i otvori **prozor uvoza** (`apps/qnc-ai-card-ingest`) za tu karticu.
2. Svaka kartica ide u svoju **Ingest bazu** (projekt čije ime počinje s `Ingest `). Baza je „zamjena za
   karticu": kopija ili link klipova, posteri, filmstrip, val, prijepis, AI kadrovi.
3. **Pozadinski radnik** (`tools/qnc-ingest-worker`) radi posao po planu predloška, neovisno o prozorima.
4. Novinar otvara **AI Media Assist**: prijepis, označavanje teksta, izjave i složene izjave.
5. **MA Script**: zaglavlje priloga (tada nastaje projekt priče koji uzima bazu), pisanje u tri stupca,
   snimanje OFF-a, pregled za urednika.
6. **S-Story** (radne verzije) i **Story** (konačna priča s pokrivalicama na V2/A2).
7. **Export**: datoteka (MXF), Express iz prerendera, XML za drugi program, cue sheet.

### 1.3 Arhitektonska načela koja kod provodi

| Načelo | Kako se vidi u kodu |
|---|---|
| Baza projekta je jedina istina | Svaki upis ide kroz vlasnika tablice u `qnc-db-broker`; forme čitaju u pozadinskim nitima i crtaju kopiju. |
| Forma je samo raspored | `apps/*` imaju po 20–30 redaka; `qnc-editorial-desktop` → `qnc-form-host` → `qnc-editorial-application` (korijen slaganja) → pasivne kocke koje crtaju. |
| Kocka ima jednu odgovornost | Logika bez egui-ja (`qnc-program-segments`, `qnc-source-timeline`, `qnc-script`) odvojena od crtanja (`qnc-segment-panel`, `qnc-source-timeline-view`, `qnc-script-panel`). |
| Ugovori i katalozi umjesto koda | Raspored, tipke, miš, boje, profili kamera, profili scenarija i polja exporta su JSON u `contracts/`, `catalogs/`, `seed/`. |
| Svaka radnja ima šifru | Tipka, gumb i miš postaju isti `ActionEvent{action_id, value, target}` i idu istim putem. |
| Izvor se samo čita | Kartica i izvor imaju samo list/stat/read; nijedan pronađeni put ne piše na izvor. |
| Player je zaseban proces | `qnc-player-runner` s vlastitim satom (zvučni uređaj je master); sučelje dobiva slike kroz mmap, ne kroz socket. |
| Pozadina ustupa playeru | Radnici imaju niži prioritet i staju dok player svira. |
| Sve što korisnik uredi je commit | Dnevnik projekta bilježi retke prije i poslije; Undo, Redo i povratak projekta čitaju dnevnik. |
| Bez tihih zadanih vrijednosti | Nepostojeća postavka je kontrolirana greška (AI mapa, mapa baza, boja slike bez metapodataka, plan radnika). |
| Samo Rust | Vanjski su samo ffmpeg/ffprobe (izvršne datoteke) i ONNX Runtime. |

### 1.4 Tehnologije

- Rust, Cargo workspace (resolver 2).
- Sučelje: egui/eframe 0.31 s wgpu.
- Baza: SQLite kroz rusqlite 0.32 (`bundled`).
- Zvuk: cpal 0.17.1 (izlaz i snimanje), prsten `rtrb` bez zaključavanja.
- Dekodiranje: ffmpeg kao proces; libav u procesu samo uz feature `libav` (kocka `qnc-libav-decode` je
  izvan workspacea).
- AI: Parakeet (ONNX, DirectML), wav2vec2 (candle), Silero VAD, SigLIP, Florence-2, RIFE; svaki kao
  zaseban plug-in proces s JSON linijama (`qnc-plugin-process`), lokalno ili na AI serveru.
- Windows je ciljna platforma (Win32 tray, job objekti, icacls zaštita mapa).

---

## 2. Karta sustava i tok podataka

### 2.1 Procesi

| Proces | Izvor | Uloga |
|---|---|---|
| `qnc-ai-tray` | `apps/qnc-ai-tray` | Jedan primjerak; prati diskove, otvara prozore uvoza, izbornik, zaustavljanje i brisanje baza. Drži job objekt koji gasi sve što je pokrenuo. |
| `qnc-ai-card-ingest` | `apps/qnc-ai-card-ingest` | Jedan po bazi; vozi Ingest aplikaciju bez forme (Select, Odaberi sve, Uvezi), pokazuje trake napretka. |
| `qnc-ingest-worker` | `tools/qnc-ingest-worker` | Jedan po projektu (najam u bazi); kopija, posteri, filmstrip, val, prijepis, AI. |
| Forme | `apps/qnc-ingest`, `qnc-media-assist-audio-ai`, `qnc-ma-script`, `qnc-ma-audio`, `qnc-ma-video`, `qnc-s-story`, `qnc-story`, `qnc-ai-projects`, `qnc-ai-settings`, `qnc-ai-admin`, `qnc-story-header-form`, `qnc-ai-ask` | Svaka je svoj prozor (maksimiziran kroz `qnc-form-window`). |
| `qnc-player-runner` | `tools/qnc-player-runner` | Player; dijete forme, jedan po klijentu, ponovno se koristi kroz sesije. |
| ffmpeg dekoderi | `qnc-media-decode`, `qnc-ffmpeg-decode` | Djeca playera, radnika i rendera. |
| `qnc-program-output-host` | `tools/` | Vanjski ekran; čita istu mapu slika. |
| `qnc-prerender` | `tools/qnc-prerender` | Jedan po projektu; renderira jedinice priče u pozadini. |
| `qnc-export` | `tools/qnc-export` | XML, nacrt, Express, render iz originala, cue sheet. |
| AI plug-inovi | `tools/qnc-transcribe-*`, `qnc-shot-content-siglip`, `qnc-shot-caption-florence`, `qnc-letter-align` | Pokreće ih `qnc-plugin-process`. |
| `qnc-ai-server` | `tools/qnc-ai-server` | Opcionalno; TLS s pribadanjem otiska i tokenom, pokreće plug-inove na drugom računalu. |
| `qnc-conformance` | `tools/qnc-conformance` | Provjera pravila arhitekture (C1–C15 i strukturne provjere); polazno stanje 16 poznatih grešaka. |

### 2.2 Podsustavi i njihove kocke

Popis je po odgovornosti. Imena su bez prefiksa `qnc-`.

**A. Baza i stanje projekta**
- `db-broker` (posrednik, pisac, autorizer), `db-contract`, `write-lease`, `store-jobs`.
- `project-store` (registar, stvaranje i brisanje projekta, zaštita mapa, predlošci), `project-jobs`,
  `project-session`, `project-close`, `active-project-read`, `work-settings`, `user-settings`,
  `workstation-identity`.
- Dnevnik: `change-capture`, `project-journal`, `journal-revert`, `project-restore`, `project-history`,
  `project-history-view`.
- Vlasnici tablica: `program-db`, `script-db`, `virtual-shots`, `clip-sound`, `clip-marks`,
  `newsroom-sheet-db`, `skeleton-db`, `skeleton-versions`, `wizard-db`, `artifact-db`, `transcript-db`,
  `letter-db`, `prerender-db`, `shot-db`, `shot-content-db`, `media-record-db`, `source-index-db`,
  `content-store` (+ `content-read`).
- Baze kartica: `ingest-base`, `base-cards`, `base-contents`, `base-statements`, `base-admin`,
  `stopped-work`, `ingest-store` (registar računala).

**B. Player i izlaz**
- `broadcast-player` (`TransportEngine`, `FrameClock`), `broadcast-engine` (`Runtime`), `audio-output`,
  `video-output`, `player-frame-transport`, `player-client`, `player-launcher`, `player-input`,
  `player-contract`, `player-timeline`, `player-clip-content`, `program-output`, `playback-activity`,
  `playback-priority`, `monitor`, `monitor-state`, `monitor-panel`, `shuttle`, `trim-play`,
  `playhead-moves`, `paint-pace`, `process-job`, `json-transport`.

**C. Dekodiranje, medij, slika, zvuk**
- `media-stream`, `media-readahead`, `media-decode`, `ffmpeg-decode`, `libav-decode`, `decoder-catalog`,
  `decoder-jobs`, `mxf-index`, `mxf-sound`, `mp4-sound`, `sound-range`, `pixel-convert`, `gpu-raster`,
  `frame-timebase`, `keyframe-nav`, `keyframe-jump`, `loudness`, `gain`, `level-curve`, `part-sound`.

**D. Priča: od baze do datoteke**
- `program-input` (čita presjek priče i gradi playlistu), `program-playlist` (čista playlista),
  `program-loudness`, `render-unit`, `program-render`, `prerender-launch`, `unit-join`, `fcp7-xml`,
  `export-launch`, `export-choice`, `export-box`, `export-preset`, `export-templates`, `smooth-joins`,
  `frame-interp`, `cue-sheet`.

**E. Model montaže**
- `program-segments` (model u memoriji, nacrti, „uzeto"), `program-view` (čista projekcija),
  `program-commands`, `segment-panel`, `segments-keys`, `subsegment-edit`, `subsegment-panel`,
  `trim-overlay`, `trim-stills`, `side-pieces`, `sync-cover`, `sync-session`, `wrap-session`,
  `edit-edge`, `edit-cut`, `edit-step`, `edit-verbs`, `edit-words`, `snap`, `match-frame`,
  `program-filmstrip`, `program-waveform`, `zoom-words`, `pending-marks`, `lane-choice`, `ai-broll`,
  `broll-suggest`, `script-draft`.

**F. Source timeline, unos, forme**
- `timeline-model`, `timeline`, `source-mark-focus`, `source-panel`, `source-timeline`,
  `source-timeline-view`, `source-dock`, `source-preview`, `clip-window`, `timeline-assets`, `wave`,
  `wave-view`, `fine-wave`.
- Unos: `keyboard-shortcut`, `key-intents`, `key-preset`, `key-list`, `key-row`, `key-focus`,
  `key-cheatsheet`, `action-event`, `mouse-map`, `wheel-jog`, `touchpad`, `touch-gestures`,
  `gesture-steps`, `panel-focus`, `panel-map`, `focus-walk`, `text-cursor`.
- Ljuska: `form-window`, `form-host`, `form-look`, `form-pieces`, `title-bar`, `board`,
  `editorial-desktop`, `editorial-application`, `editorial-blocks`, `ai-editorial-layout`,
  `desktop-theme`, `theme-styles`, `ui-kit`, `ui-text`, `media-card`, `media-pool-*`, `pool-*`,
  `right-panel`.
- Izjave: `virtual-short-cards`, `short-save`, `virtual-short-stills`.

**G. Ingest**
- Izvori: `source-contract`, `source-reader`, `source-volumes`, `source-bindings`, `card-readers`,
  `incoming`, `incoming-watch`, `dir-browser`, `dir-browse-jobs`, `source-browse`.
- Select: `ingest-select`, `ingest-select-run`, `scanner`, `camera-detector`, `camera-patterns`,
  `camera-profiles`, `camera-adapter`, `camera-profile-adapter`, `camera-generic-file`,
  `camera-qnc-base`, `ingest-cameras`, `sony-metadata`, `source-groups`, `source-timecode`,
  `source-channels`, `media-probe`, `ffprobe-metadata`, `record-probe`, `media-metadata`,
  `media-metadata-compose`, `media-records`, `record-completion`.
- Uvoz: `ingest-selection-write`, `ingest-import-run`, `ingest-import-worker`, `ingest-import-bar`,
  `ingest-plan`, `ingest-work-plan`, `import-fit`, `transport-resolver`, `media-checksum`,
  `ingest-conductor`, `ingest-orchestrator`, `breaking-news`.
- Forma: `ingest-application`, `ingest-desktop`, `ingest-blocks`, `ingest-layout`, `ingest-pieces`,
  `ingest-clip-list`, `ingest-preview-source`, `story-start`, `story-overlay`.

**H. Pozadinski rad, tray, čarobnjak**
- `background-jobs`, `filmstrip`, `filmstrip-worker`, `wave-worker`, `missing-posters`, `clip-posters`,
  `poster-create`, `media-optimize`, `content-artifacts`, `work-progress`, `work-progress-view`,
  `done-count`, `worker-wake`.
- `tray`, `tray-mode`, `tray-menu`, `card-watch`, `attached-cards`, `card-autoselect`, `card-ingest`,
  `card-eject`, `autoplay-guard`, `wizard-open`, `ai-open`, `window-front`, `app-mark`,
  `wizard-text`, `wizard-steps`, `wizard-flow` (bez korisnika).
- Postavke: `settings-board`, `settings-block`, `user-settings-view`, `locations-view`,
  `project-templates-view`, `project-advanced-view`, `ai-settings-view`, `ai-templates-view`,
  `ai-engines-view`, `ai-server-view`, `shot-labels-view`, `card-readers-view`, `tray-settings-view`,
  `incoming-view`, `export-templates-view`, `project-blocks`, `project-desktop`.

**I. Prijepis i AI**
- `plugin-process`, `transcribe-jobs`, `transcribe-run`, `transcribe-queue`, `transcript`,
  `transcript-panel`, `stream-transcript`, `clip-transcripts`, `take-heard`, `speech-vad`,
  `word-align`, `ctc-align`, `letter-align`, `letter-times`, `wav2vec2`, `parakeet-onnx`.
- Kadrovi: `shot-detect`, `shot-analysis`, `shot-content`, `shot-content-run`, `shot-caption*`,
  `shot-labels*`, `shot-examples`, `shot-vocabulary`, `clip-shots`, `siglip`, `florence2`.
- Smještaj: `ai-catalog`, `ai-catalog-edit`, `ai-engines`, `ai-features`, `ai-store`, `ai-place`,
  `ai-tls`, `llm-place`, `translate`, `text-translate`.

**J. Scenarij, glas, zaglavlje**
- `script`, `script-db`, `script-profile`, `script-profile-editor`, `script-panel`,
  `script-writer-panel`, `script-export`, `script-files`, `read-check`, `read-pace`,
  `session-readings`.
- `voice-record`, `voice-take`, `voice-clip`, `voice-catalog`, `title-card`, `level-meter`, `level-bar`.
- `story-header`, `story-header-view`, `newsroom-sheet`, `newsroom-sheet-model`, `field-spec`,
  `settings-form`.

### 2.3 Tok jednog okvira forme

Redoslijed u `qnc-form-host/src/lib.rs:58-111`:

1. `pace.bind_player`: player budi ponovno crtanje.
2. `application.poll`: kanal kataloga, `preview.poll` (player, cue, sredstva), posteri, čitač izjava,
   `short_save.follow`, pa `sync_preview_view` (`qnc-editorial-application/src/lib.rs:207-257`) ovim
   redom: `segments.poll` → kopija pogleda previewa uz čuvanje IN/OUT-a → oznake na čekanju → slike →
   `SourceTimeline::sync` → `segments.set_source` → wrap → `focus.poll` → pogled segmenata → slike zooma.
3. `pace.after_poll` zakazuje crtanje.
4. Tipke: `qnc_key_intents::action_ids_in` najprije uzima tipku playa, zatim za svaki događaj opseg panela
   u fokusu, pa opsege forme. Svaka šifra ide zasebno kao `ActionEvent`.
5. Upozorenja, prozor povijesti projekta, pitanje.
6. Crtanje: `render_desktop` vraća najviše jednu namjeru (klik, kotačić, povlačenje). Namjere miša prolaze
   kartu miša i postaju `ActionEvent`.

`dispatch` → `PanelFocus::route` → `route_once` (lanac prioriteta: povijest, izbor panela, tekst, undo uz
uzetu oznaku, JKL, play u zoomu, bočni dijelovi, pokazivač, panel u fokusu). Što nitko ne uzme ide u
`application_action`.

### 2.4 Tok od geste do baze (Story)

1. Tipka ili klik → radnja kataloga → `SegmentCommand::from_action`.
2. `apply_command` mijenja **nacrt** u memoriji (`marker_edit`, `slot_move`, `slot_trim`, `cut_part`,
   `slip`, `part_sound`, `level_line`). Ništa nije zapisano.
3. `refresh_view` gradi pogled s primijenjenim nacrtom.
4. Enter → `confirm_program` → `write_keyed` predaje upis piscu `StoryWriter` bez čekanja.
5. Pisac (zasebna nit) šalje zahtjev posredniku; vlasnik `qnc-program-db` radi cijelu izmjenu u jednoj
   transakciji; posrednik dopisuje commit dnevnika.
6. `poll()` uzme odgovor i pozove `reload()`; presjek priče čita nit `qnc-story-read`.
7. `apply_read` zamijeni spremljene vektore, probudi prerender i ponovno uzme ono što je Spremi zapisao.

### 2.5 Tok slike i zvuka (player)

- **Niti playera:** glavna petlja (1 ms; jedini vlasnik `Runtime`), `player-monitor-post` (kopija u mmap),
  TCP prihvat i nit po spojnici, `qnc-audio-device` i povratni poziv cpal-a (stvarno vrijeme),
  `player-convert`, `qnc-decoder-open`, `qnc-decoder-retire`, `player-backfill`.
- **Niti forme:** `player-client` (1 ms kad radi, 8 ms u mirovanju), `player-frame-client`, čitači
  izlaza djeteta.
- **Veze:** pokretanje i pozdrav su JSON linije na stdin/stdout; naredbe i stanje idu binarnim okvirom
  preko TCP-a na 127.0.0.1 s dva tokena; slike idu kroz mapiranu datoteku
  `%TEMP%\qnc-player-frame-<sesija>-<uuid>.map` (8 mjesta po 8 MB) i imenovani događaj.
- **Sat:** zvučni uređaj je master (`AudioOutput::playback_position_ns`); `FrameClock` iz tog otkucaja
  računa koja je slika na redu. Bez uređaja pada na `Instant`.
- **Put slike:** bajtovi (`media-stream`, `media-readahead`) → dekoder (ffmpeg ili libav) → pretvorba
  YUV→RGBA (`pixel-convert`, `gpu-raster`) → mjesto u bazenu → `Presenter` → mmap → forma crta.
- **Put zvuka:** dekoder → PCM staze → prsten bez zaključavanja → povratni poziv primjenjuje pojačanja,
  rute, krivulje i podlogu atomima.

### 2.6 Tok ingesta

1. `CardWatch::look` svake 2 s; kartica se smiruje 5 s; `camera_of`, `card_originals`, `known_card`.
2. Nova kartica: orkestrator napravi bazu; tray pokrene prozor s `QNC_WORK_PROJECT=<baza>`.
3. **Select** (`qnc-ingest-select/src/run.rs:26-139`): popis poznatih klipova → otkrivanje rasporeda
   kartice → grupe (original, proxy, XML) → zapis kamere → probe samo kad treba → objava u serijama.
4. **Uvezi:** odabir se upiše, radnik se probudi.
5. **Radnik:** jedna nit po koraku plana; kopija čeka postere; valovi i filmstrip rade cijelo vrijeme;
   izjave se slušaju iz zvuka vala; red prijepisa nakon kopije i valova; AI redom kadrovi → sadržaj →
   opisi; sve stoji dok player svira.
6. **Kopija** (`qnc-ingest-import-worker/src/copy.rs`): čitanje po 32 MiB dva unaprijed, xxh64, `sync_all`,
   ponovno čitanje i usporedba; odredište `<projekt>/<original|proxy>/<put na kartici>`.

### 2.7 Tok prijepisa

1. `read_sound` čita kanal u `Read.samples` i ustupa playeru.
2. `hear_while_read` uzima blok kad je 35 s u međuspremniku (ili sve kad je čitanje gotovo).
3. Govor: Silero VAD ako ga katalog imenuje, inače glasni rasponi iznad praga klipa.
4. Svaki raspon se reže na tihim mjestima (≤30 s), šalje s 2 s preklopa, na 16 kHz, kao WAV.
5. Riječi dobivaju slike klipa; `after_kept` izbacuje riječi koje je preklop već zapisao.
6. `Quality::Best`: `corrected_by_fine` hrvatskim modelom prepisuje riječi, a zadržava Parakeetovu
   interpunkciju i velika slova.
7. `save` primjenjuje pravila preklapanja; panel rečenice slaže s `sentences()`.

### 2.8 Tok od priče do datoteke

- `program-input` čita **jedan** presjek priče, gradi playlistu (`program-playlist`), dodaje gotove
  jedinice iz `prerender-db`.
- `render-unit` opisuje jedinicu i njezin otisak (FNV-1a). `program-render` renderira jedinicu: zvuk na
  drugoj niti, slike cjevovodom u ffmpeg, drugi ffmpeg slaže MOV s PCM s24.
- `qnc-prerender` (pozadina, najam u bazi): `.partial` datoteka, preimenovanje, objava retka, čišćenje.
- `unit-join`: spajanje jedinica u MXF OP1a, mjerenje glasnoće, limiter.
- `qnc-export`: `--xml`, `--draft`, `--express`, `--render`, `--cue`.

---

## 3. SQLite arhitektura

### 3.1 Datoteke

| Datoteka | Gdje | Način dnevnika | Tko je stvara |
|---|---|---|---|
| Registar `qnc-projects.db` | `<korijen>/data/` | WAL, `synchronous=NORMAL`, čekanje 5 s | `qnc-project-store` `open_registry` (`lib.rs:867`) |
| Baza projekta `project.db` | mapa projekta | WAL (postavljen pri stvaranju, `lib.rs:1460`) | `ensure_workspace_db` (`lib.rs:883`) |
| Radne priče `story-draft-<n>.db` | uz `project.db` | nikad WAL; `connect` koristi PERSIST | `ProjectDb::with_companion` (`qnc-db-broker/src/database.rs:126`) |
| AI rezultati `ai.db` | uz `project.db` | isto (PERSIST) | isto |
| Ingest baza | obični projekt s imenom `Ingest …`, mapa iz `data/ingest-bases.json` | kao `project.db` | `create_ingest_base` |
| Registar izvora `data/ingest_registry.db`, `qnc-cameras.db`, AI baze računala | `data/` | WAL | vlastite kocke |

Postavke računala i korisnika nisu u SQLiteu nego su JSON datoteke u `data/` i `data/users/<korisnik>/`.

### 3.2 Otvaranje veze (posrednik)

`qnc-db-broker/src/database.rs:294` `connect`:

- samo čitanje ili čitanje i pisanje, nikad stvaranje (datoteka mora postojati);
- `busy_timeout` 5 s, `trusted_schema=OFF`, `foreign_keys=ON`;
- za pisanje: ostaje WAL ako je već WAL, inače PERSIST; `synchronous=FULL`; `SQLITE_FCNTL_PERSIST_WAL`;
- jedna veza po modulu tablica, sve na istoj datoteci;
- `ProjectDb::open` najprije provjeri da `public_project_settings` ima točno jedan redak s traženim
  `project_id`.

### 3.3 Tko piše

- **`ProjectDbWriter`** (`transport.rs:233`): jedna nit po piscu s redom. `call` čeka, `submit` vraća
  `Pending`. Nakon 2 s mirovanja (`IDLE_RELEASE`) zatvara klijenta; sljedeći zahtjev sve ponovno otvara.
- **Modul tablica** (`OwnedTables`): shemu stvara u `attach` pod `BEGIN IMMEDIATE`, zatim postavlja
  autorizer (`owned.rs:153`) koji dopušta upis samo u vlastite tablice, TEMP tablicu dnevnika i dodavanje
  u dnevnik.
- **Udaljeno** (LAN/intranet): isti `Request` preko `/v1/project-db`. Radne priče i `ai.db` su samo lokalni.
- **Mimo posrednika pišu:** `qnc-project-store` (registar i postavke projekta), `qnc-content-store`
  (katalog klipova i `ingest_runtime`, vlastiti `connect`), `qnc-ingest-base` (oko 26 izravnih
  `Connection::open`).

### 3.4 Čitanje

Nema dugih presjeka. Čitači otvaraju kratke veze samo za čitanje i čitaju u pozadinskim nitima:

- potpis kataloga svake 2 s; verzije S-Storyja svake 2 s; administracija baza svakih 5 s;
- scenarij svake 2 s; prijepisi svake 1 s; preset tipki svake 1 s;
- `SettingsReader::read` otvara registar i `project.db` pri svakom pozivu i ponavlja do 10 puta dok je
  baza zauzeta.

### 3.5 Transakcije

- Upis modula: `begin_write` (`qnc-write-lease`) je IMMEDIATE transakcija, ili SAVEPOINT kad je posrednik
  već otvorio transakciju.
- Upis pod najmom (`database.rs:269`): `BEGIN IMMEDIATE`, provjera najma u `ingest_runtime`, upis modula,
  COMMIT ili ROLLBACK. Radnik koji je izgubio najam ne zapiše ništa.
- Priča: jedna transakcija po upisu obuhvaća izmjenu, provjeru rupa pokrivalica, zaborav povijesti
  objekata i novu reviziju (`qnc-program-db/src/store.rs:104-120`).

### 3.6 Dnevnik projekta

1. Kad se pridruži modul s nepraznim popisom `JOURNALED`, `start_journal` otvara dodatnu vezu i stvara
   `project_journal` i `project_journal_changes`.
2. `qnc_change_capture::install` stvara TEMP tablicu `qnc_change_pending` i tri TEMP okidača po tablici;
   retci se spremaju kao JSON, blobovi kao `x:<hex>`.
3. Upis modula puni TEMP tablicu unutar svoje transakcije.
4. Nakon uspješnog upisa (`database.rs:210`): ako je upis izmjena, `commit()` uzme retke (`take`) i u
   zasebnoj transakciji doda commit; ako nije (odabir), retci se uzmu i odbace.
5. Commit nosi vrijeme, autora (`korisnik@računalo`), modul, radnju, `undoable`, `refers`.
6. Undo i Redo stogovi izvode se ponovnim prolaskom kroz commitove modula (`stacks`).
7. `qnc-journal-revert` vraća redak po redak po ključu; odbija cijeli korak (`journal.changed_since`) ako
   je trenutni redak drukčiji od očekivanog, ne gledajući labave stupce (`LOOSE`).
8. Povratak projekta: svaki modul vraća svoje commitove nakon trenutka u jednoj transakciji; najprije
   proba svih modula, zatim primjena svih.

### 3.7 Stanje projekta

- Aktivni projekt: registar `app_settings.active_project_id`.
- `QNC_WORK_PROJECT` veže proces za jedan projekt (samo lokalni registar).
- Vlasnik projekta: `project_owner.qnc_user` (korisnik OS-a pri stvaranju); bez zapisa smije svatko.
- Ingest baza se prepoznaje po imenu koje počinje s `Ingest `.
- Najmovi i obustave (`stopped_work`) su u `ingest_runtime` baze projekta.

### 3.8 Tablice po vlasniku

| Vlasnik | Tablice |
|---|---|
| `project-store`, registar | `projects`, `app_settings`, `project_search`, `users`, `sessions`, `source_templates`, `project_templates`, `module_state`, `local_runtime_settings`, `project_storage_locations`, `project_template_kv`, `project_template_sources`, `source_template_kv`, `project_origin`, `project_owner` |
| `project-store`, `project.db` | `project_settings`, `project_members`, `project_template_snapshot`, `project_workflow_steps`, `project_workflow_state`, `project_data_revisions`, `project_settings_kv`, `project_snapshot_kv`, `project_workflow_step_kv`, `project_origin`, `project_owner` |
| `project-journal` | `project_journal`, `project_journal_changes` |
| `program-db` | `story_items`, `story_markers`, `story_marker_slots`, `story_state` (u dnevniku); `story_object_history`, `story_revision`; `story_undo` (ostatak, ne piše se) |
| `script-db` | `script_blocks`, `script_profile`, `script_voice`, `script_voice_takes`, `script_sessions` (u dnevniku); `script_undo` (ostatak) |
| `virtual-shots` | `virtual_shots`, `virtual_shot_parts` (u dnevniku), `virtual_shot_numbers` |
| `clip-sound` | `clip_sound` (u dnevniku) |
| `clip-marks` | `clip_marks` (u dnevniku) |
| `newsroom-sheet-db` | `project_story_sheet`, `project_story_values` (u dnevniku) |
| `skeleton-db` | `skeleton_versions` (u dnevniku) |
| `wizard-db` | `wizard_steps` |
| `artifact-db` | `filmstrip_artifacts`, `filmstrip_frames`, `wave_artifacts` |
| `transcript-db` | `clip_transcripts`, `transcript_queue`, `transcript_quotes` |
| `letter-db` | `word_letters` |
| `prerender-db` | `prerender_units` |
| `content-store` | `clips` i povezane, `ingest_runtime` |
| `media-record-db`, `source-index-db` | `media_*`, `source_records`, dokumenti dokaza |
| `shot-db`, `shot-content-db` (`ai.db`) | `clip_shots`; `clip_content`, `shot_label_vectors` |
| `ingest-base` (izravni SQL) | u bazi: `ingest_base_closing`, `ingest_base_info`, `ingest_base_links`, `ingest_base_only_new`, `ingest_base_sources`; u priči: `story_ingest_bases`, `story_clips` |

Model priče: `story_items` je jedna tablica s `role` `segment` ili `cover`. Slot je par markera
(`"<početni>|<završni>"`); `story_marker_slots` je izvedena i gradi se iznova nakon svake izmjene.
Lead-in i lead-out su redci segmenata s rednim brojevima −1 000 000 i 1 000 000 000. Verzija S-Storyja je
zasebna baza u kojoj radi isti modul.

---

## 4. Katalog postojećih finesa i invarijanti (NE DIRATI)

Oznaka svake stavke koristi se u `AUDIT_PLAN.md`. Uz svaku: gdje je, što radi i što bi nepažljiva izmjena
pokvarila.

### 4.1 Baza i dnevnik (DB)

| Oznaka | Gdje | Što radi i zašto | Što se kvari |
|---|---|---|---|
| DB-1 | `db-broker/src/database.rs:327`, `project-store/src/lib.rs:1470` | `SQLITE_FCNTL_PERSIST_WAL`: mapa projekta zabranjuje brisanje, pa SQLite ne smije brisati WAL pri zatvaranju. | Zastoji 1,5–3 s pri svakom zatvaranju pisca. |
| DB-2 | `database.rs:308-314` | PERSIST osim kad je baza već WAL; posrednik nikad ne nameće način. | Dnevnik koji se ne može obrisati; greške pri zatvaranju. |
| DB-3 | `transport.rs:27` | `IDLE_RELEASE` 2 s: zatvoren projekt mora se moći obrisati dok forme rade. | `delete_project` ne može preimenovati mapu. |
| DB-4 | `transport.rs:253` | Pisac otvara bazu na svojoj niti. | Forma stoji do 1 s. |
| DB-5 | `database.rs:157-169` | Modul se najprije veže na radnu priču (shema nastaje tamo), tek onda `ATTACH … AS project`. | Shema radne priče nastaje u Storyju. |
| DB-6 | `owned.rs:164-185` | Uske dozvole autorizera (TEMP okidači, `sqlite_temp_master`). | Modul može mijenjati tuđu shemu ili dnevnik ne radi. |
| DB-7 | `database.rs:230` | Shema dnevnika nastaje na zasebnoj vezi, jer modul nakon autorizera ne smije DDL. | Dnevnik se ne može stvoriti. |
| DB-8 | `database.rs:219` | Retci upisa koji nije izmjena (odabir) uzimaju se i odbacuju. | Odabir ulazi u sljedeći commit. |
| DB-9 | `change-capture/src/lib.rs:70` | `take` izbacuje izmjene bez promjene; prazan skup nije commit. | Prazni koraci Undo. |
| DB-10 | `journal-revert/src/lib.rs:166`, okidači | Blob kao `x:<hex>`; kodiranje i dekodiranje mijenjaju se zajedno. | Vraćanje kvari blobove. |
| DB-11 | `journal-revert/src/lib.rs:114` | Ključ se uspoređuje s `IS ?` (NULL dijelovi). | Redak s NULL ključem se ne nalazi. |
| DB-12 | `script-db/src/undo.rs:13`, `program-db/src/undo.rs:14` | Labavi stupci (`LOOSE`): odabir, glas, pečati se ne provjeravaju i ne vraćaju. | Svaki Undo pada s `changed_since`. |
| DB-13 | popisi `JOURNALED` i popis u `project-restore/src/lib.rs:16` | Novi modul s dnevnikom mora u oba popisa. | Povratak pada s `journal.piece_unknown`. |
| DB-14 | `project-journal/src/lib.rs:207` | `undo` i `redo` nisu koraci Undo; `restore` jest. | Undo nakon povratka ne radi. |
| DB-15 | `database.rs:39`, `skeleton-db/src/store.rs:42-46` | Novi broj verzije je najveći od tablice i diska plus 1. | Nova verzija dobije staru `story-draft-n.db`. |
| DB-16 | `database.rs:59`, `ingest-base` `NAME_PREFIX` | Baza se prepoznaje po prefiksu imena; odbija se S-Story i upis priče ili scenarija u bazu. | Priča nastaje u bazi kartice. |
| DB-17 | `project-store/src/lib.rs:787-861` | Brisanje: registar u otvorenoj transakciji → otključavanje → preimenovanje mape u `.deleting-…` → commit → brisanje datoteka; pri neuspjehu vraćanje. | Projekt u popisu bez datoteka. |
| DB-18 | `lib.rs:1072` | Mapa za brisanje mora imati ime `safe_dir_name(id)` i ne smije biti simbolička veza. | `remove_dir_all` izvan projekta. |
| DB-19 | `lib.rs:493-534` | Stvaranje: `create_dir` (nikad postojeća mapa), baza, zaštita, kratka transakcija registra. | Dva projekta u istoj mapi. |
| DB-20 | `lib.rs:1272-1300,1381` | Zaštita mape (icacls zabrana brisanja), iznimka za `prerender` i `exports`, postavlja se samo kad je nema, bez prozora konzole. | Korisnik slučajno obriše medij; bljeskanje konzole. |
| DB-21 | `lib.rs:1814` | Izbor predloška: korisnik → računalo → prvi vidljivi; upisuje se samo izričit izbor korisnika. | Baza kartice bez AI-ja (kvar od 24. 11.). |
| DB-22 | `ingest-base/src/lib.rs:477-479` | Skidanje prefiksa `\\?\` za URI u `ATTACH`. | Kopija baze u priču ne radi. |
| DB-23 | `ingest-base/src/lib.rs:489` | `copy_tables` kopira samo retke; shemu grade vlasnici (`prepare_story`). | Tablica bez indeksa i pogleda vlasnika. |
| DB-24 | `ingest-base/src/lib.rs:716-771` | `new_base` i `make` vraćaju prethodni aktivni projekt i `projects_root`. | Tray promijeni aktivni projekt korisniku. |
| DB-25 | `work-settings/src/lib.rs:187`, `local.rs:17` | Vezani projekt samo lokalno; ponavljanje dok je baza zauzeta. | Proces radi na krivom projektu; lažne greške. |
| DB-26 | `program-db/src/store.rs:104-139` | Jedna transakcija po upisu; provjera rupa uspoređuje „gore nego prije". | Polovična izmjena vidljiva drugom procesu; korisnik ne može skratiti već kratku pokrivalicu. |
| DB-27 | `program-db/src/store/schema.rs:58-68` | Revizija je izvan tablica u dnevniku. | Undo vraća reviziju i čitači ne vide promjenu. |
| DB-28 | `content-store/src/database.rs:704-774` | Konačni redak ignorira ponovnu objavu faze kamere; poster se ne prepisuje praznim. | Select kvari uvezene klipove. |

### 4.2 Player i izlaz (PL)

| Oznaka | Gdje | Što radi i zašto | Što se kvari |
|---|---|---|---|
| PL-1 | `broadcast-player/src/transport_engine.rs:416-422`, `581-601` | `play()` ne otvara, ne dekodira i ne puni; sva priprema je u mirovanju. | Play više nije trenutan. |
| PL-2 | `:14-16,1182` | Zdrav međuspremnik `max(burst·4, min_prebuffer)`. | Zastoj pri startu ili dekodiranje cijelog izvora. |
| PL-3 | `:187,1101-1110` | Zvuk 1,5 s ispred slike; prsten 2 s. | Kasna slika isprazni uređaj. |
| PL-4 | `:1098-1153` | Zasebni kursori zvuka i slike. | Slika na čekanju izgladni PCM. |
| PL-5 | `:632-664` | Najviše dvije slike po otkucaju; veći zaostatak skače na zadnju. | Rafal slika nakon zastoja. |
| PL-6 | `:653-657` | Slika koja nije spremna drži zadnju; nikad pauza ni starija slika. | Trzanje ili vraćanje slike. |
| PL-7 | `:638-651` | OUT je isključiva vremenska granica, ne zahtjev dekoderu. | Zadnja slika se ne drži cijeli interval. |
| PL-8 | `:265-320` | Oporavak od podbačaja bez izmišljenog PCM-a. | Tišina ili šum umetnuti u program. |
| PL-9 | `:990-1001` | Ponovni play nakon kraja traži pravi cue. | Potrošeni medij dobije krive oznake. |
| PL-10 | `frame_clock.rs:77-91` | Točna racionalna aritmetika, bez zbrajanja intervala. | Pomak na 29,97 i 59,94. |
| PL-11 | `audio-output/src/queue.rs:222-241,521-541` | Riječ vrata `generacija<<1 | svira`; proizvođač ne gura dok povratni poziv ne potvrdi. | Stari PCM nakon cuea ili pauze. |
| PL-12 | `queue.rs:574-583` | Podbačaj zatvara vrata; nastavak mora biti izričit. | Tihi nastavak s pomakom. |
| PL-13 | `queue.rs:515` | U povratnom pozivu nema alokacije, brave ni loga; sve je atom. | Pucketanje. |
| PL-14 | `queue.rs:363-427` | `timing_revision` kao seqlock; položaj ograničen na predani PCM. | Sat ide ispred zvuka. |
| PL-15 | `device.rs:52-62,80` | Bez popisa formata kad uređaj već radi u traženom; tok svira tišinu od otvaranja. | 250 ms po otvaranju; klik pri startu. |
| PL-16 | `player-frame-transport/src/lib.rs:142-161` | Redoslijed upisa mjesta; bez `flush()` po slici. | Poderana slika; zastoj playa na Windowsu. |
| PL-17 | `lib.rs:200-213` | 8 ponavljanja i čekanje 2 ms, koje pokriva i izgubljena buđenja. | Slika kasni ili se gubi. |
| PL-18 | `player-runner/src/main.rs:333-335,168-171` | Nit sata samo predaje `Arc`; pikseli nikad kroz kontrolnu spojnicu. | Kopija u mmap zaustavi sat. |
| PL-19 | `main.rs:431-437`, `544` | Prioritet `ABOVE_NORMAL`; `say()` umjesto `println!`. | Pozadina uzima procesor; panika na zatvorenoj cijevi. |
| PL-20 | `control.rs:120-128,205-212` | Spojnice natrag u blokirajući način; zahtjev istječe za 2 s. | Odgovori pripisani krivom zahtjevu. |
| PL-21 | `player-client/src/lib.rs:392-401,423-470` | Niz cueova sažima se na zadnji; isti odgovor nikoga ne budi; starija slika nikad ne zamijeni noviju. | Zaostajanje playheada; stalno crtanje. |
| PL-22 | `connection.rs:573-575,770-797` | Mapa slika briše se ako sesija ne krene; gašenje s 2 s pa prekid. | Ostaci u `%TEMP%`; viseći procesi. |
| PL-23 | `broadcast-engine` `lib.rs:809`, `decode_input.rs:86` | Dekoderi se zatvaraju i otvaraju na pozadinskim nitima. | Zastoj 70–350 ms na niti playera. |
| PL-24 | `broadcast-engine/src/lib.rs:904-921` | Nova generacija odbacuje pretvorbe u tijeku. | Slika starog klipa nakon cuea. |
| PL-25 | `input.rs:12-31,380` | `PREBUFFER=8`, `OUTPUT_SLOTS=12`, `CONVERT_IN_FLIGHT=4`, yuv420p 8-bit. | Memorija ili glatkoća na laptopu. |
| PL-26 | `paint-pace:56-63`, `playhead-moves:139-146` | Bez ritma crtanja dok svira; Space u zoomu svira od playheada. | Stalno crtanje; skok na IN. |

### 4.3 Dekodiranje, playlista, render (RN)

| Oznaka | Gdje | Što radi i zašto | Što se kvari |
|---|---|---|---|
| RN-1 | `program-playlist/src/lib.rs:153-198` | Čvrst redoslijed prolaza: stavke → slika leadova → A1 → A2 crossfade → rupe A2 → Ton A2 u Offove → krivulje → provjera. | Tko drži A2 i koje rute dobiju rampe. |
| RN-2 | `crossfade.rs:38-48`, `level_curve.rs:9-18`, `a1_joins.rs:128` | Šifre izvora (`part:<seg>:base_audio`, `cover:<id>:audio`, `:lead`, `:tail`) su protokol između prolaza. | Fadeovi, rupe i krivulje tiho nestanu. |
| RN-3 | `build.rs:13-15`, `contract.rs:466` | Off bez A1 je prazna stavka (crno i tišina) i dopuštena je. | Cijela priča se odbija. |
| RN-4 | `build.rs:194-205` | Zvuk pokrivalice uvijek iz originala, slika smije iz proxyja. | Zvuk lošije kvalitete u exportu. |
| RN-5 | `contract.rs:206-227` | Fade i rampa u apsolutnim slikama programa. | `split_at` kvari fadeove. |
| RN-6 | `a1_joins.rs:130-136` | Rupa je „razina 0" kao fade nulte duljine, ne uklonjen izvor. | Rupa promijeni duljinu ili izvore. |
| RN-7 | `program-input/src/load.rs:60-63,79-88` | Jedan presjek priče; normalizacija prije sound assista; ništa se ne piše. | Stari segment s novom pokrivalicom. |
| RN-8 | `program-input/src/build.rs:27,43` | Izvori 2:1 i 1:2 broje se u stopi priče. | Duljine u mješovitim projektima. |
| RN-9 | `render-unit/src/lib.rs:13-15,121-144` | Mjesto jedinice nije u otisku; serde atributi i redoslijed polja su dio otiska; FNV-1a. | Sve jedinice se renderiraju iznova. |
| RN-10 | `program-render/src/lib.rs:32,212-225` | `UNIT_FORMAT=4`; ključ sadrži samo ono što mijenja sliku i zvuk. | Nepotreban ponovni render. |
| RN-11 | `encoder.rs:39-79` | `-bf 0`, VBV četvrt sekunde, libopenh264 (licenca), jedan enkoder po procesu. | Bitrate spojene datoteke; licenca. |
| RN-12 | `lib.rs:100-165` | Parametri XDCAM-a i isprepletenog izlaza. | Datoteka koju emitiranje odbija. |
| RN-13 | `lib.rs:244-245,361-364` | Zvuk na drugoj niti; `+faststart`; vremenska skala jednaka `fps_num`. | Render sporiji od stvarnog vremena; 4,6 s otvaranja. |
| RN-14 | `lib.rs:453,564-568` | Preskočeni uzorci ili slike su greška, nikad popuna. | Tihi pomak slike i zvuka. |
| RN-15 | `tools/qnc-prerender/src/main.rs:192-253` | `.partial`, preimenovanje samo dok je najam, potvrda najma prije objave. | Dva procesa objave istu jedinicu. |
| RN-16 | `main.rs:170-178,276-311,353-357` | Bez čišćenja dok export drži najam; isti `CoverRule` za prerender i export. | Export izgubi jedinice; otisci se razlikuju. |
| RN-17 | `unit-join/src/lib.rs:84-131,207-227` | Strop limitera, radna datoteka i preimenovanje. | Preglasna ili polovična datoteka. |
| RN-18 | `fcp7-xml/src/lib.rs:92-111,181-202` | Bez preklapanja na zvučnim trakama, mono `<audio>` po kanalu. | Edius ne svira zvuk. |
| RN-19 | `media-decode/src/process.rs:386-414,559-673` | Redoslijed gašenja dekodera; ugovor pumpe (uzastopni redni brojevi, rastući pts). | Viseći ffmpeg; slika na krivom mjestu. |
| RN-20 | `ffmpeg-decode/src/lib.rs:61-126,523-526,673-709` | Redoslijed argumenata; `BELOW_NORMAL`, ne `IDLE`; isti filtar za CLI i libav. | Vremena slika; brzina filmstripa. |
| RN-21 | `libav-decode/src/lib.rs:206-210` | `av_frame_unref` prije čitanja. | Curenje oko 3 MB po slici. |
| RN-22 | `media-readahead/src/lib.rs:26,58-65` | Blokovi 256 KiB, 32 MiB naprijed, proračun 768 MiB. | Zastoji na kartici ili memorija. |
| RN-23 | `mxf-index/src/lib.rs:51,72-76`, `mxf-sound/src/lib.rs:19,298-306` | Indeks samo uz jednu particiju; djelitelji jednaki FFmpegu. | Krive slike ili razina zvuka. |
| RN-24 | `pixel-convert/src/model.rs:73-121` | Nedostajuća boja je greška. | Krive boje bez upozorenja. |
| RN-25 | `loudness/src/lib.rs:115-203` | K-filtar, vrata −70 LUFS i −10 LU, najviše 20 dB. | Glasnoća exporta. |

### 4.4 Model montaže Story i S-Story (ST)

| Oznaka | Gdje | Što radi i zašto | Što se kvari |
|---|---|---|---|
| ST-1 | `program-db/src/store/slots.rs:5-17` | Redoslijed `finalize_story`: leadovi → granični markeri → granice klipova S-Storyja → markeri iza priče → spajanje → slotovi → vezivanje pokrivalica → odabir. | Pokrivalice izgube slot. |
| ST-2 | `slots.rs:368,386-477` | Identitet slota je par markera; pokrivalica bez slota ima duljinu 0, ali se ne briše. | Pokrivalice nestaju. |
| ST-3 | `markers.rs:94-107,137,166` | Marker se miče strogo između susjeda; `roll_cover` pomiče IN pokrivalice; pomak se nikad ne odbija zbog pokrivalice. | Marker preskoči susjeda. |
| ST-4 | `markers.rs:187-245`, `program-segments/src/slot_trim.rs:41-183` | Skraćenje slota: zadnji se ne skraćuje, razliku uzima prvi prazan slot iza, inače zadnji. **Nacrt i baza moraju se mijenjati zajedno.** | Zoom pokazuje jedno, baza zapiše drugo. |
| ST-5 | `markers.rs:253-315` | Brisanje praznog slota: samo Story, ne slot s pokrivalicom, ne zadnji. | Pokrivalica se obriše sa slotom. |
| ST-6 | `markers.rs:19-46`, `slots.rs:250-315` | Marker na zauzetoj slici osvježava postojeći; marker u pokrivenom slotu dijeli pokrivalicu. | Dvostruki markeri. |
| ST-7 | `segments.rs:141-152` | Novi segment pretvara `program_end` u obični M kad zadnji slot ima pokrivalicu. | Pokrivalica se rastegne preko klipa. |
| ST-8 | `rules.rs:93-112` | Stopu priče određuje prvi segment; samo 1:1, 2:1, 1:2. | Mješovite stope. |
| ST-9 | `segments.rs:492-573` | Položaji markera računaju se u slikama priče. | Gubitak slike na neparnim duljinama. |
| ST-10 | `leads.rs:11-12,58-99,161-213` | Leadovi se pišu samo kad se razlikuju; promjena lead-ina pomiče markere; bez postavki leadova je kontrolirana greška. | Markeri se rasipaju. |
| ST-11 | `clip_slots.rs:22-79` | U S-Storyju su markeri granice klipova; granice leadova se preskaču. | Marker na leadu. |
| ST-12 | `compound.rs:152-156` | Složena izjava je jedan segment; pauza je Off prethodnog klipa; smooth samo 1:1. | Krivi zvuk na spoju. |
| ST-13 | `segments.rs:20-27`, `program-segments/src/writes.rs:27-31` | Nepročitani OFF je prazno mjesto i prepoznaje se po obliku. | OFF nestane pri slanju u Story. |
| ST-14 | `program-segments/src/confirm.rs:144,168` | Jedno uzeto u isto vrijeme. | Dva nacrta se miješaju. |
| ST-15 | `commands.rs:42-47,172-176` | Undo i Redo najprije odbace nacrte; zoom zatvara samo `clear_focus`. | Nacrt preživi Undo. |
| ST-16 | `lib.rs:405-407`, `writes.rs:205-235` | Životni ciklus B-roll kadra; nepotvrđeni stariji od 60 s se zaboravljaju. | Siročad u poolu. |
| ST-17 | `slot_move.rs:60-121` | Čuvari kraja klipa prije i poslije pomaka. | Pokrivalica preko kraja klipa. |
| ST-18 | `program-view/src/edit_stills.rs:124-169,566-580` | Zoom klipa ima točno tri prozora; player ide na uzetu stranu tek kad se pomakne. | Pravilo zooma iz 3a. |
| ST-19 | `subsegment-edit/src/lib.rs:305-334` | `forget_parts_gone` čuva od indeksa koji više ne postoje. | Pad (kvar od 8. 11.). |
| ST-20 | `subsegment-edit/src/lib.rs:1331-1333`, `script-db` `together` | Roll ili pomak dijela je jedan upis i jedan korak Undo. | Pola pomaka u Undu. |
| ST-21 | `edit-edge/src/lib.rs:36-104` | `nudged` odbija, `moved` i `dragged` ograničavaju, `slipped` čuva duljinu. | Rub izvan klipa. |

### 4.5 Source timeline, unos, sučelje (UI)

| Oznaka | Gdje | Što radi i zašto | Što se kvari |
|---|---|---|---|
| UI-1 | `timeline-model/src/lib.rs:64-70` | `enlarged`: 1/13 sa svake strane. | Prozor izjave i 13 sličica filmstripa. |
| UI-2 | `:132-143` | IN/OUT se ne normaliziraju dok playhead nije potvrđen. | Oznake se stisnu na duljinu 1. |
| UI-3 | `:233-248` | Neoznačeni IN/OUT su početak i kraj klipa tek uz potvrđen playhead. | Pozivatelji koji računaju na `None`. |
| UI-4 | `source-mark-focus:136-139` | OUT je isključiv; cue ide na `out−1`. | Slika iza OUT-a. |
| UI-5 | `source-panel:60-66,283-315` | `RangePlay`: staje samo pri prelasku OUT-a. | Play staje odmah nakon cuea na IN. |
| UI-6 | `source-panel:116-123,194-198` | Enter pušta bez vraćanja; Esc vraća pa pušta. | Enter poništi pomak. |
| UI-7 | `source-timeline/src/lib.rs:55,344-363` | `KEEP_MARK` je svoja radnja, ne Enter. | Klik hoda panelima. |
| UI-8 | `:65,301-303` | `SAME_ENTER` 150 ms. | Enter koji spremi traku doda i izjavu. |
| UI-9 | `:591-632` | Spremljeni zvuk klipa primjenjuje se jednom; zadano se ne zapisuje. | Prepisivanje korisnikova izbora. |
| UI-10 | `zoom.rs:77-85,132-161` | Zoom ostaje na zadnjoj strani; tri čvrsta prozora. | Pravilo zooma iz 3a. |
| UI-11 | `timeline/src/marker_reach.rs:21` | `MARKER_REACH` 40 px. | Oznaka se ne može uhvatiti. |
| UI-12 | `timeline/src/lib.rs:1373-1409` | Pritisak koji je spremio ne miče ništa do puštanja. | Spor klik postane povlačenje. |
| UI-13 | `:1015-1019`, `:1338-1340` | Jedna namjera po okviru; desna tipka nakon kotačića nije klik. | Dvostruke radnje. |
| UI-14 | `keyboard-shortcut:520-547,599-616` | Tab kao modifikator; djeluje pri puštanju; `of_frame`. | Tab + strelica i sam Tab. |
| UI-15 | `key-intents:63-75` | `keep_keys`; tipka playa prva; opseg fokusa zasjenjuje formu. | Tipke odu u egui. |
| UI-16 | `key-list:69-74` | Koraci s brojem, primijenjeni jednom. | Jedna strelica dvije radnje. |
| UI-17 | `panel-map:66-91` | Panel u smjeru mora biti cijeli s te strane; bez kruga. | Alt+lijevo ide na source timeline. |
| UI-18 | `wheel-jog:95-131` | Jedan korak po okviru, ostatak se prenosi. | Kotačić preskače slike. |
| UI-19 | `panel-focus/src/text.rs:21-61` | Tipke teksta idu source timelineu, fokus ostaje na tekstu. | I/O ne rade u prijepisu. |
| UI-20 | `form-window:17-54,65-89` | Prozor nastaje u radnoj površini, maksimiziranje u drugom okviru. | Manji prazan prozor pri otvaranju. |
| UI-21 | `wave/src/lib.rs:20-43` | `WAVE_RENDER_VERSION=4`; 50 točaka u sekundi. | Svi valovi se rade iznova. |
| UI-22 | `wave-view:52-84,125-194` | Predmemorija mreže; amplituda od −54 dBFS. | Brzina crtanja; čitljivost vala. |
| UI-23 | `source-preview:186-216,424-433` | Vremena ponovnih pokušaja; klip koji čeka zapis javlja mirovanje. | Zastoj između radnika i previewa. |
| UI-24 | `source-preview:566-593` | Promjena razine ili kanala bez ponovnog otvaranja. | Monitor se zacrni. |
| UI-25 | `virtual-short-cards:51-53,142-207` | `chosen_single`; kartica `saving:` preživi čitanje. | Ažuriraj prepiše složenu izjavu. |
| UI-26 | `settings-block` `Pen` | Jedina kocka stila postavki. | Svaka grupa drugog izgleda. |

### 4.6 Ingest (IN)

| Oznaka | Gdje | Što radi i zašto | Što se kvari |
|---|---|---|---|
| IN-1 | `source-contract/src/lib.rs:124-179` | Pravila segmenata puta i šifre izvora (`[A-Za-z0-9_-]`). | Izlazak iz izvora; jedan loš URI ruši sve izvore. |
| IN-2 | `source-reader/src/local.rs:115-196` | Veličina prije i poslije; zamjensko listanje za dijeljenu mapu. | Mrežni čitač kartica ne radi. |
| IN-3 | `dir-browser/src/lib.rs:12-29` | Prazan serijski broj i put bez slova diska prolaze. | UNC kartice se odbijaju. |
| IN-4 | `source-bindings/src/lib.rs:189,221,321-335` | Način traya Local isključuje mrežne čitače; disk prati svoje slovo. | Zastoj na nedostupnom Jetsonu. |
| IN-5 | `card-readers/src/lib.rs:124-186,202` | Čitač čita svoja nit svake 2 s; poziv nikad ne čeka mrežu; serijski iz imena mape. | Tray stoji 64 s. |
| IN-6 | `incoming-watch/src/lib.rs:13-125` | Pogled 5 s, mirovanje 10 s, preskače datoteke u dolasku. | Uvoz polovične datoteke. |
| IN-7 | `ingest-select/src/scan.rs:40-190` | Kartica se traži prema gore i dvije razine dolje (64 mape). | Proxyji kao zasebni klipovi. |
| IN-8 | `scan.rs:76-166`, `artifact-db/src/store.rs:93-95` | Klip se uklanja samo uz `NotFound` i samo ako nije uvezen. | Brisanje uvezenih klipova. |
| IN-9 | `metadata.rs:182-246` | Deklarirani zapis se ne probea u Selectu. | Select traje minutama. |
| IN-10 | `record-probe/src/lib.rs:228-231` | Neuspjeh ffprobea je prekid, ne konačan ishod. | Klip trajno „nije klip". |
| IN-11 | `ingest-import-worker/src/copy.rs:6-199` | 32 MiB, dva unaprijed, zastoj 60 s, otkucaj 20 s; čitanje bez predmemorije. | Brzina kopije; lažni gubitak najma. |
| IN-12 | `copy.rs:44-55,131` | `sync_all`, ponovno čitanje, usporedba zbroja. | Neprovjerena kopija. |
| IN-13 | `optimize.rs:35-38` | Datoteka nastaje pod konačnim imenom (mapa ne dopušta preimenovanje). | Kopija ne uspijeva. |
| IN-14 | `process.rs:57,89-151,213-216` | Pauza samo dok svira; ništa nakon gubitka najma; kopija jednim radnikom. | Dva radnika pišu isto. |
| IN-15 | `config.rs:50-60` | Nepoznat izvor: izvori se čitaju ponovno. | Kartica ubačena kasnije ne radi. |
| IN-16 | `sony-metadata/src/xml.rs:56-87`, `groups.rs:54-79` | Granice XML-a; uparivanje po UMID-u, nikad po imenu. | Krivi proxy uz original. |
| IN-17 | `source-timecode/src/lib.rs:112-195` | Zapis kamere nikad ne pada na TC probea; drop-frame vraća `None`. | Krivi timecode. |
| IN-18 | `media-probe/src/process.rs:51-236` | Popis argumenata, zabranjeni demuxeri, rok 30 s. | Probe visi. |
| IN-19 | `ingest-application/src/dispatch.rs:54-77`, `playback_guard.rs:29-47` | Radnje izvora odbijene dok je zauzeto; play prekida Select. | Dvostruki Select. |

### 4.7 Pozadinski radnik, tray, čarobnjak (WK)

| Oznaka | Gdje | Što radi i zašto | Što se kvari |
|---|---|---|---|
| WK-1 | `tools/qnc-ingest-worker/src/main.rs:25-29` | Radnik je `BELOW_NORMAL`. | Prijepis pada na 2,6× stvarnog vremena. |
| WK-2 | `run.rs:53-59`, `main.rs:48-61` | Najam u jednom izrazu; ponovna provjera nakon rada. | Dva radnika; uvoz koji nitko ne uzme. |
| WK-3 | `run.rs:44` | Projekt bez `artifacts.order` je greška. | Tihi zadani plan. |
| WK-4 | `run.rs:98,349-356,466-474` | Brojač krugova s čuvarom. | Kasni uvoz bez nadzora; X se ne čita. |
| WK-5 | `run.rs:396` | Kopija čeka postere. | Posteri čekaju tri minute iza kopije. |
| WK-6 | `run.rs:119-124,294` | Težine dirigenta; mjesta prijepisa. | Prijepis gladuje. |
| WK-7 | `run.rs:298` | Nadzor gleda aktivnost, najam i zatvaranje cijeli rad. | Brisanje baze čeka. |
| WK-8 | `main.rs:166-183,251-259` | X na filmstripu ili valu: servis se slaže ponovno s kopijom postavki. | Upis u postavke projekta. |
| WK-9 | `background-jobs/src/lib.rs:18,148,320-322` | `TRIES=2`; odustali klip se ne vraća u red. | Servis radi do roka od sat vremena. |
| WK-10 | `artifact-db/src/store.rs:77` | Filmstrip se broji samo sa statusom `ready`; `read_made` vraća samo šifre. | Polovični filmstrip kao gotov; sporo čitanje. |
| WK-11 | `work-progress/src/lib.rs:155-242` | „Čuto" se broji iz baze, ne iz reda. | Trake padaju na 0. |
| WK-12 | `missing-posters/src/lib.rs:41` | Četiri postera odjednom, svaki se piše čim stigne. | Posteri kasne. |
| WK-13 | `tray/src/windows.rs:156-178,287-288` | Maska ikone s nulama; `SetForegroundWindow` prije izbornika. | Smeće u ikoni; izbornik se ne zatvara. |
| WK-14 | `tray/src/alert.rs:107-127` | Prozor iznad svih bez aktiviranja. | Poruka se otvori minimizirana. |
| WK-15 | `windows.rs:311-357` | Pitanja kroz `qnc-ai-ask`; nepoznat odgovor je siguran odgovor. | Brisanje bez potvrde. |
| WK-16 | `apps/qnc-ai-tray/src/main.rs:35-37,210,229` | `SETTLE` 5 s, `READ_TRIES` 5; brisanje tek kad job stane. | Čitač koji kasni; baza napola obrisana. |
| WK-17 | `process-job/src/lib.rs:32` | Job gasi sve potomke s trayem. | Radnici ostaju nakon izlaza. |
| WK-18 | `card-eject/src/lib.rs` | Redoslijed: zaključaj → odmontiraj → dopusti → izbaci → pusti → ukloni uređaj; nikad na silu. | Kartica se odmah ponovno spoji; gubitak podataka. |
| WK-19 | `autoplay-guard/src/lib.rs:77` | AutoPlay se otkazuje bez promjene postavki sustava. | File Explorer se otvara. |
| WK-20 | `apps/qnc-ai-card-ingest/src/eject.rs:41-50` | Izbacivanje samo kad baza ništa ne drži na kartici. | Forma spriječi izbacivanje. |
| WK-21 | `main.rs:437-475` | Brisanje baze kao zaseban proces bez vezanog projekta. | Prozor drži bazu koju briše. |
| WK-22 | `wizard-open/src/lib.rs:26-44` | Forma se ne veže za bazu; „radi" po putu programa. | Forma zaključana na bazu. |

### 4.8 Prijepis i AI (TR)

| Oznaka | Gdje | Što radi i zašto | Što se kvari |
|---|---|---|---|
| TR-1 | `transcribe-run/src/lib.rs:35-38,262` | Komad 30 s, preklop 2 s, prozor 35 s. | Riječi nestaju na rubovima. |
| TR-2 | `:98-116` | `padded` i rezanje pri svakoj danoj liniji. | Gubitak 56 s teksta (kvar od 12. 11.). |
| TR-3 | `:415-462` | `ECHO_FRAMES=25`; samo prva nova riječ smije se odbaciti. | Pravi ponovljeni izrazi („ne, ne"). |
| TR-4 | `:514-548,580-617` | Staje samo dok svira; zoom uvijek ima mjesto. | Prijepis stoji dok korisnik montira. |
| TR-5 | `:803-831` | Bazen bira po izmjerenoj brzini; `strong_count==1` znači slobodan. | Dva posla u jednom programu. |
| TR-6 | `transcribe-jobs/src/audio.rs:21-197` | Filtar preuzorkovanja, pragovi, razina govora, tiha mjesta. | Whisper čuje „Hvala." |
| TR-7 | `transcript-db/src/correct.rs:19-207` | Poravnanje dvaju modela; `styled`; `without_echoes`. | Dvostruke riječi; gubitak interpunkcije. |
| TR-8 | `transcript-db/src/store.rs:198-273,344-361` | Brzi nikad ne prepisuje fini; novije preko starijeg riječ po riječ. | Gubitak hrvatskog prolaza. |
| TR-9 | `store.rs:89` | `read_spoken` i `read_transcribed` su različiti. | Tihi klipovi se prepisuju zauvijek. |
| TR-10 | `transcribe-queue/src/lib.rs:176-189,236,281-295` | Prekinuti prvi, zatim najkraći; `PART_ENGINE`. | Nastavak od početka. |
| TR-11 | `transcript/src/sentences.rs:12-34` | Rečenica završava na pauzi 0,7 s ili velikom slovu novog retka. | Tekst bez odlomaka. |
| TR-12 | `speech-vad/src/lib.rs:22-33` | Parametri Silera. | Pozadinski glas se ne prepoznaje. |
| TR-13 | `parakeet-onnx/src/lib.rs:45-81` | Zagrijavanje svake duljine (DirectML). | Zastoj na prvom komadu svake duljine. |
| TR-14 | Prioriteti plug-inova | Parakeet ispod normalnog; SigLIP i Florence najniži. | Prijepis kasni iza AI kadrova. |
| TR-15 | `shot-detect/src/lib.rs:62-145`, `parts.rs:11-209` | Pragovi rezova, zuma i panorame. | Lažni rezovi i zumovi. |
| TR-16 | `shot-db` `ANALYSIS_VERSION=3`, `shot-content-db` `CONTENT_VERSION=4` | Dižu se zajedno. | Sadržaj vezan na stare dijelove. |
| TR-17 | `shot-analysis/src/lib.rs:38-43,327` | 2 slike u sekundi, serije po 16, do 4 dekodera; indeks serije. | Slike na krivom kadru. |
| TR-18 | `plugin-process` | 64 MB po liniji, mirovanje 30 s, rok između linija. | Lažni rok na dugim poslovima. |
| TR-19 | `ai-tls`, `ai-server` | Otisak na listu, usporedba tokena u stalnom vremenu. | Neovlašten pristup AI serveru. |

### 4.9 Scenarij, glas, zaglavlje (SC)

| Oznaka | Gdje | Što radi i zašto | Što se kvari |
|---|---|---|---|
| SC-1 | `voice-record/src/lib.rs:196-197,130-133` | `create_new` osim za praznu datoteku; odustajanje skraćuje na 0. | Snimka se ne može ponoviti. |
| SC-2 | `:183-189,209` | Samo konfiguracija na stopi projekta; nikad preuzorkovanje; kanal 0. | Zvuk druge stope u projektu. |
| SC-3 | `:98-109,257-260` | Tok u vlastitoj niti; zaglavlje se prepiše pri zaustavljanju. | Neispravan WAV. |
| SC-4 | `voice-take/src/lib.rs:36,135-143` | Najkraće čitanje 0,5 s; `free_name` po prefiksu. | Drugi OFF prepiše prvi. |
| SC-5 | `voice-clip/src/lib.rs:79-213` | Kodiranje u privremenu mapu pa kopija; parametri XDCAM HD422. | Klip koji player ne otvara. |
| SC-6 | `script-db/src/store.rs:55-66` | Odbijen upis u bazu kartice; izmjena je jedna transakcija. | Scenarij u bazi; pola koraka u Undu. |
| SC-7 | `store.rs:444-532` | Svojstva spoja pripadaju mjestu, ne dijelu. | Spoj ode s dijelom pri pomaku. |
| SC-8 | `store.rs:623-645` | M markeri ostaju uz svoje riječi kroz LCS. | Markeri skliznu pri uređivanju teksta. |
| SC-9 | `script/src/lib.rs:165-167,1227-1266` | Red upisa; učinci tek nakon zadnjeg upisa. | Uređivač se isprazni prije upisa. |
| SC-10 | `script/src/lib.rs:793-795`, `session.rs:42-98` | Jedan mikrofon; Space je oznaka dok se snima. | Dvije snimke odjednom. |
| SC-11 | `script/src/view.rs:575` | Blok pamti izjavu samo uz isti klip i IN/OUT. | Krivi potpis uz blok. |
| SC-12 | `cue-sheet/src/lib.rs:96-108,206-208` | Leadovi broje vrijeme; segmenti istog bloka su jedan element. | Kriva vremena za režiju. |
| SC-13 | `story-header/src/lib.rs:43,136-139,197` | Imena spojena zarezom; spremanje preživi promjenu projekta. | Zaglavlje se pita dvaput. |

---

## 5. Pokrivenost čitanja

| Podsustav | Pročitano u cijelosti | Djelomično ili samo pretraga |
|---|---|---|
| Baza i dnevnik | `db-broker`, `change-capture`, `project-journal`, `journal-revert`, `project-restore`, `project-history`, `project-store` (bez testova), `write-lease`, `active-project-read`, `clip-marks`, `skeleton-db`, `base-*`, `user-settings` | `db-contract`, `contracts`, `project-jobs`, `project-session`, `wizard-db`, JSON u `contracts/` |
| Player | `broadcast-player`, `audio-output`, `player-frame-transport`, `player-client`, `player-runner`, male kocke | `broadcast-engine`, `video-output`, `program-output` (posredno), `player-contract` (nije) |
| Render i dekodiranje | `program-input`, `program-playlist`, `render-unit`, `program-render`, `unit-join`, `prerender`, `export` | kocke dekodiranja i spremnika (posredno) |
| Model montaže | `program-db`, `program-segments`, `edit-edge` | `program-view`, `subsegment-edit` (dijelovi), ostalo pretraga |
| Source timeline i sučelje | `source-panel`, `source-timeline`, `timeline-model`, `panel-focus`, `editorial-*`, `form-host`, `keyboard-shortcut` | `timeline` (crtanje nije), `source-preview` (pola), `desktop`, `media-pool-*` |
| Ingest | `ingest-import-worker`, `ingest-select`, `source-reader` (lokalno), `source-bindings`, `card-readers`, `incoming*` | `source-reader` udaljeno, `ingest-store` |
| Radnik i tray | `qnc-ingest-worker`, `qnc-ai-tray`, `qnc-ai-card-ingest`, `tray`, `card-*`, `background-jobs`, `work-progress` | `filmstrip-worker`, `wave-worker`, `missing-posters`, `artifact-db` |
| Prijepis i AI | `transcribe-*`, `transcript-db`, `speech-vad`, `shot-detect`, `shot-analysis`, `shot-content-run`, `plugin-process`, `ai-server` | `siglip`, `florence2`, `shot-caption*`, `ai-catalog` |
| Scenarij i glas | `voice-*`, `script`, `script-db`, `script-export`, `cue-sheet`, `story-header` | paneli, `read-check`, `session-readings` |

---

## 6. Razlike između pravila (AGENTS.md 3a) i koda

Ovo nisu greške dok korisnik ne odluči što vrijedi. Korisnik je 2026-11-29 odlučio o većini (R1, R2, R4,
R5, R6 i druge); odluke i što je još otvoreno su u `AUDIT_PLAN.md`, poglavlje D. Tablica ispod opisuje
stanje koda prije tih odluka.

| # | Pravilo 3a | Što kod radi | Gdje |
|---|---|---|---|
| R1 | A1 u Storyju je zaključan; spoj dva segmenta nije M. | Svaki spoj ima oznaku, uzima se s Ctrl+M i zapisuje `RollJoin`, `SetJoinSound`, `SetJoinPicture`; `TrimSegment`, slip i zamjena mijenjaju A1 i duljinu. | `program-view/src/markers.rs:77-90`, `program-segments/src/marker_edit.rs:14-23`, `cut_part.rs:457-475` |
| R2 | Razliku na kraju upije zadnji slot. | Uzima je prvi prazan slot iza, a tek onda zadnji. | `program-db/src/store/markers.rs:209-241` |
| R3 | Zoom ima uvijek tri prozora. | Slot pomaknut cijeli daje četiri slike, linija razine dvije. | `program-segments/src/trim_zoom.rs:39-41`, `edit_stills.rs:222-239,551-559` |
| R4 | Delete briše samo uzeto. | Briše i samo izabrani slot (pokrivalicu ili klip u S-Storyju). | `program-segments/src/delete.rs:31-48` |
| R5 | Backspace je Undo. | Uz izabranu pokrivalicu ili marker je „undo izabranog". | `commands.rs:169-171` |
| R6 | Lijevi klik uz uzeto sprema kao Enter. | Uz uzeti IN/OUT klik samo postavlja playhead; povučena oznaka ostaje nacrt do Entera. | `source-timeline/src/lib.rs:351-355` |
| R7 | Tipke djeluju samo na panel u fokusu. | Dio radnji radi s bilo kojeg panela i seli fokus. | `panel-focus/src/route.rs:159-171,396-508`, `lib.rs:31-46` |
| R8 | Enter potvrđuje uzeto. | Bez uzetog hoda na sljedeći panel. | `route.rs:437-581` |
| R9 | Kotačić = strelice. | Uz uzetu traku kotačić miče playhead, strelice gase traku; Ctrl+kotačić bez uzetog uzima bližu oznaku. | `source-timeline/src/lib.rs:541-552`, `timeline/src/lib.rs:941-953` |
| R10 | Miš i geste daju se kartom. | Prepoznavanje (Shift+klik, dvoklik, srednja tipka, zone) je u kodu timelinea; karta samo imenuje radnju. | `timeline/src/lib.rs:927,932,2488-2524` |
| R11 | Stanje rada ne živi u egui memoriji. | U njoj su fokus kartice, otvoreni tab, veličine panela, položaj zooma, zastavice povlačenja. | `media-card/src/lib.rs:627-666`, `right-panel/src/lib.rs:39-50`, `trim-overlay/src/lib.rs:84,247` |
| R12 | Pokrivalica se mijenja Overwriteom. | Baza zamjenjuje pokrivalicu bezuvjetno; čuvar je samo u pogledu. | `program-db/src/store/covers.rs:118` |
| R13 | M marker postoji samo na sloju pokrivalica. | U S-Storyju su M markeri granice klipova (što odgovara odjeljku o modelu reza). Dva odjeljka 3a se ne slažu. | `clip_slots.rs:48-79` |

Zastarjela dokumentacija: `docs/zoom-skeleton.md` [C] još opisuje tri mjesta na traci slota, što je
uklonjeno; `AGENTS.md` odjeljak 4 kaže „Nijedna", a kopirane su 254 kocke; `docs/07` i `docs/11` na koje se
conformance poziva ne postoje.
