# Kocke QNC-AI-ja

Popis je napravljen iz koda 26. 12. 2026. (`main`, 040499e). U mapi `crates/` je 410 kocki. Svaka je ovdje navedena jednom, u skupini kojoj njezin glavni posao pripada; skupine su dodane radi čitanja, u kodu ih nema. Puni naziv kocke je `qnc-` i naziv iz tablice.

## Kako se od njih slaže aplikacija

1. **Kocka** radi jedan posao. Kocke koje rade odvojene su od kocki koje samo crtaju.
2. **Ugovor kocke** (`contracts/modules/`) piše što prima, što daje i što ne smije.
3. **Raspored** (`contracts/ui/*.layout.json`) kaže koji panel stoji na kojem mjestu i koji gumbi postoje.
4. **Ploča** (`qnc-board`) po rasporedu stavlja panele na mjesta.
5. **Program** (`apps/`) samo kaže koju grupu rasporeda otvara: AI Media Assist, MA Script, S-Story i Story su ista osnova s drugim rasporedom.

Gumb, tipka i miš šalju istu šifru radnje; radnju izvodi kocka, a rezultat se zapisuje u bazu projekta.

## 1. Baza, dnevnik i postavke projekta (33)

| Kocka | Što radi |
|---|---|
| `db-broker` | jedini put do baze projekta: svaki upis ide kroz nju |
| `db-contract` | čitanje ugovora baza |
| `content-store` | baza sadržaja: klipovi, uvoz, mediji |
| `content-read` | čitanje klipova iz baze, bez upisa |
| `artifact-db` | filmstrip i val svakog klipa |
| `change-capture` | hvata retke koje jedan upis promijeni |
| `project-journal` | dnevnik projekta: tko, kada, što |
| `journal-revert` | vraća ili ponavlja jedan korak dnevnika (Undo, Redo) |
| `project-restore` | vraća cijeli projekt na izabrani trenutak |
| `project-history` | povijest projekta |
| `project-history-view` | prozor povijesti (Ctrl+Shift+H) |
| `write-lease` | dopušta upis samo onome tko drži posao |
| `project-store` | stvaranje, otvaranje i brisanje projekata, predlošci |
| `project-session` | stanje forme Projekt |
| `project-jobs` | rad s projektima u pozadini |
| `project-close` | zatvaranje projekta |
| `project-application` | sloj aplikacije Projekt |
| `project-desktop` | forma Projekt |
| `project-desktop-adapter` | Projekt unutar zajedničkog prozora |
| `project-blocks` | dijelovi forme Projekt |
| `project-texts` | tekstovi forme Projekt i Postavki |
| `project-templates-view` | izbor predloška projekta |
| `project-advanced-view` | napredne postavke predloška |
| `active-project-read` | koji je projekt aktivan |
| `work-settings` | postavke rada aktivnog projekta |
| `store-jobs` | rad s nekom bazom u pozadini |
| `clip-follow` | prati jednu vrijednost klipa u bazi |
| `playback-activity` | javlja pozadini da player svira |
| `playback-priority` | teški poslovi čekaju dok player radi |
| `newsroom-sheet` | obrazac podataka priče |
| `newsroom-sheet-db` | obrazac priče u bazi projekta |
| `newsroom-sheet-model` | obrazac priče kao podaci |
| `field-spec` | opis jednog polja |

## 2. Kartice, kamere i izvori (35)

| Kocka | Što radi |
|---|---|
| `card-watch` | prepoznaje ubačenu karticu |
| `attached-cards` | spojene kartice poznatih kamera |
| `card-autoselect` | sama odlazi na karticu u Ingestu |
| `card-eject` | sigurno izbacivanje kartice |
| `card-readers` | čitači kartica na mreži |
| `autoplay-guard` | sprječava AutoPlay Windowsa za kartice |
| `camera-patterns` | katalog rasporeda mapa kamera |
| `camera-detector` | prepoznaje kameru po rasporedu mapa |
| `camera-profiles` | profili kamera kao tekst, bez izmjene koda |
| `camera-profile-adapter` | čita kameru po profilu |
| `camera-adapter` | zajednički ulaz za svaku kameru |
| `camera-generic-file` | pojedinačna datoteka bez kartice |
| `camera-qnc-base` | naša baza kartice kao kartica |
| `ingest-cameras` | kamere koje Ingest zna čitati |
| `sony-metadata` | Sony XML zapisi |
| `record-format-plugin` | format kamere kao dodatak |
| `scanner` | pregled kartice, samo čitanje |
| `source-contract` | adresa izvora |
| `source-reader` | čitanje izvora, bez upisa |
| `source-bindings` | koji je izvor na kojoj mapi ili adresi |
| `source-volumes` | spojeni diskovi i serijski brojevi |
| `source-identity` | smije li izvor biti bez serijskog broja |
| `source-browse` | pregled izvora bez čekanja |
| `source-groups` | koje datoteke pripadaju istom snimku |
| `source-index-contract` | zapis popisa izvora |
| `source-index-db` | popis izvora u bazi |
| `source-channels` | tonski kanali originala |
| `source-timecode` | izvorni timecode klipa |
| `dir-browser` | preglednik mapa |
| `dir-browse-jobs` | preglednik mapa u pozadini |
| `dir-browser-panel` | preglednik mapa na ekranu |
| `transport-resolver` | gdje se neka adresa stvarno čita |
| `json-transport` | razmjena podataka preko mreže |
| `incoming` | Incoming: ulaz za klipove s FTP-a i sličnog |
| `incoming-watch` | prati što je stiglo u Incoming |

## 3. Uvoz (Ingest) i baze kartica (36)

| Kocka | Što radi |
|---|---|
| `ingest-application` | sloj aplikacije Ingest |
| `ingest-desktop` | forma Ingest |
| `ingest-desktop-adapter` | Ingest unutar zajedničkog prozora |
| `ingest-blocks` | dijelovi forme Ingest |
| `ingest-layout` | raspored forme Ingest |
| `ingest-pieces` | popis dijelova Ingesta |
| `ingest-project` | projekt na kojem Ingest radi |
| `ingest-catalog` | popis klipova projekta |
| `ingest-clip-list` | pravila popisa klipova |
| `ingest-select` | Odaberi: čitanje kartice u bazu |
| `ingest-select-run` | jedan Odaberi u pozadini |
| `ingest-selection-write` | upis izabranih klipova |
| `ingest-import-run` | Uvezi |
| `ingest-import-worker` | kopiranje ili linkanje klipova s provjerom |
| `ingest-import-bar` | traka uvoza |
| `ingest-preview-source` | klip Ingesta za player |
| `ingest-store` | baza Ingesta |
| `ingest-work-plan` | što se kopira, a što linka |
| `ingest-plan` | redoslijed koraka uvoza |
| `ingest-orchestrator` | tko i gdje izvodi korake uvoza |
| `ingest-conductor` | raspoređuje snagu računala među poslovima |
| `import-fit` | odgovara li klip onome što projekt traži |
| `media-checksum` | provjera ispravnosti kopije |
| `card-ingest` | automatski uvoz kartice bez prozora |
| `ingest-base` | baza kartice i priče nastale iz nje |
| `base-statements` | izjave iz baze kartice u projekt |
| `base-cards` | baze prikazane kao kartice |
| `base-contents` | što je u bazi |
| `base-search` | pretraga arhive baza |
| `base-search-view` | prozor pretrage arhive |
| `base-admin` | administracija baza |
| `base-admin-view` | prozor administracije |
| `linked-sources` | linkane baze kao izvori priče |
| `breaking-news` | priča Breaking news bez upisa naziva |
| `story-start` | početak priče iz baze |
| `story-overlay` | izbor: nastavi projekt ili novi |

## 4. Pozadinski rad (22)

| Kocka | Što radi |
|---|---|
| `background-jobs` | red čekanja za jedan posao nad klipovima |
| `worker-wake` | budi pozadinskog radnika |
| `work-progress` | napredak po funkciji i zaustavljanje |
| `work-progress-view` | trake napretka |
| `work-info` | „Rad u pozadini“ u zaglavlju |
| `done-count` | brojač dovršenog |
| `stopped-work` | funkcije koje je korisnik zaustavio |
| `read-pace` | koliko čitanja odjednom medij podnosi |
| `process-job` | gasi sve programe koje je program pokrenuo |
| `missing-posters` | posteri odmah nakon čitanja kartice |
| `poster-create` | izrada postera kad ga kartica nema |
| `clip-posters` | učitavanje postera |
| `filmstrip` | plan sličica filmstripa |
| `filmstrip-worker` | izrada filmstripa |
| `wave` | model vala |
| `wave-worker` | izrada vala |
| `timeline-artifacts` | filmstrip i val za source timeline |
| `timeline-assets` | čitanje gotovog filmstripa i vala |
| `content-artifacts` | veza klipova s filmstripom i valom |
| `record-probe` | dopuna podataka jednog klipa |
| `record-completion` | dopuna podataka svih klipova |
| `media-optimize` | lakša kopija za slabije računalo |

## 5. Mediji, slika i ton (29)

| Kocka | Što radi |
|---|---|
| `media-metadata` | podaci o mediju |
| `media-metadata-compose` | spajanje podataka o mediju |
| `media-records` | zapis medija |
| `media-record-db` | zapis medija u bazi |
| `media-probe` | čitanje podataka iz datoteke |
| `ffprobe-metadata` | čitanje izvještaja ffprobea |
| `media-stream` | čitanje bajtova medija |
| `media-readahead` | čitanje unaprijed |
| `media-decode` | dekodiranje |
| `libav-decode` | ugrađeni dekoder slike |
| `ffmpeg-decode` | dekodiranje kroz ffmpeg |
| `decoder-catalog` | koji dekoder koristi ovo računalo |
| `decoder-jobs` | dekoder kao dodatak |
| `mp4-sound` | ton i ključne slike MP4 |
| `mxf-index` | indeks MXF datoteke |
| `mxf-sound` | ton iz MXF-a bez slike |
| `pixel-convert` | pretvaranje boja u sliku ekrana |
| `gpu-raster` | priprema slike na grafičkoj kartici |
| `image-assets` | učitavanje sličica |
| `media-thumbnail` | sličice medija |
| `still-locator` | gdje je slika na određenom mjestu klipa |
| `frame-timebase` | računanje slika i vremena |
| `gain` | decibeli u pojačanje |
| `loudness` | glasnoća po EBU R128 |
| `sound-range` | ton jednog kanala u rasponu |
| `audio-output` | izlaz tona |
| `video-output` | izlaz slike |
| `frame-interp` | AI međuslike za Smooth |
| `title-card` | slika s tekstom za snimljeni OFF |

## 6. Broadcast player (14)

| Kocka | Što radi |
|---|---|
| `broadcast-player` | jezgra playera |
| `broadcast-engine` | spaja medije, dekodere i izlaz |
| `player-contract` | jezik kojim se player poziva |
| `player-client` | veza forme s playerom |
| `player-launcher` | pokretanje playera |
| `player-input` | klip za player |
| `player-clip-content` | podaci klipa za player |
| `player-frame-transport` | prijenos slike u monitor |
| `player-timeline` | položaj playera za timeline |
| `source-preview` | pregled jednog klipa |
| `program-output` | slika programa na vanjskom ekranu |
| `shuttle` | J, K, L |
| `playhead-moves` | kretanje playheada |
| `trim-play` | play oko reza |

## 7. Source timeline, zoom i alati reza (33)

| Kocka | Što radi |
|---|---|
| `source-timeline` | jedini source timeline, isti u svim formama |
| `source-timeline-view` | crtanje source timelinea |
| `source-dock` | zaglavlje source timelinea s gumbima |
| `source-panel` | tipke source timelinea |
| `source-mark-focus` | uzimanje IN i OUT |
| `timeline` | crtanje trake, klipova i oznaka |
| `timeline-model` | stanje svakog timelinea |
| `clip-window` | povećani dio klipa |
| `clip-marks` | zapamćeni IN i OUT i njihova povijest |
| `clip-shots` | kadrovi klipa na pregledu |
| `clip-sound` | ton izabran za klip |
| `lane-choice` | koji kanal ide na A1, a koji na A2 |
| `channel-picker` | izbornik tonskog kanala |
| `pending-marks` | IN i OUT s kojima se klip otvara |
| `fine-wave` | precizan val oko reza |
| `wave-view` | crtanje vala |
| `level-bar` | traka razine s NORM |
| `level-meter` | mjerač razine |
| `level-curve` | linija razine tona |
| `trim-overlay` | prozor zooma |
| `trim-stills` | slike u zoomu |
| `zoom-words` | riječi oko reza u zoomu |
| `edit-cut` | pravilo reza, J i L |
| `edit-edge` | pravilo ruba IN i OUT |
| `edit-step` | jedan korak strelice ili kotačića |
| `edit-verbs` | nazivi radnji montaže |
| `edit-words` | što klik na riječ znači |
| `edit-habits` | navike montaže korisnika |
| `edit-habits-view` | navike montaže u Postavkama |
| `snap` | lijepljenje na najbliži rez |
| `keyframe-nav` | traženje ključne slike |
| `keyframe-jump` | skok na ključnu sliku |
| `match-frame` | ista slika u izvoru i priči |

## 8. Priča: Story i S-Story (18)

| Kocka | Što radi |
|---|---|
| `program-db` | priča u bazi: segmenti, markeri, slotovi, pokrivalice |
| `program-commands` | što se od priče može tražiti |
| `program-segments` | montaža segmenata i pokrivalica |
| `program-view` | priča pripremljena za prikaz |
| `program-input` | priča za player |
| `program-playlist` | slojevi priče i ravna lista za player |
| `program-filmstrip` | filmstrip priče |
| `program-waveform` | val priče |
| `program-loudness` | glasnoća priče |
| `segment-panel` | redovi segmenata na ekranu |
| `segments-keys` | tipke panela segmenata |
| `wrap-session` | Wrap prikaz |
| `part-sound` | ton pojedinog segmenta ili pokrivalice |
| `sync-cover` | Sync: pokrivalica uz ton priče |
| `sync-session` | tipke Synca |
| `sound-assist` | predlaže razinu tona |
| `skeleton-db` | popis verzija S-Storyja |
| `skeleton-versions` | rad s verzijama S-Storyja |

## 9. Izjave i prijepis (25)

| Kocka | Što radi |
|---|---|
| `virtual-shots` | izjave i pokrivalice u bazi, s Undom |
| `short-save` | Dodaj izjavu, dio izjave i potpis |
| `virtual-short-cards` | kartice izjava |
| `virtual-short-stills` | IN i OUT slike izjave |
| `shot-stills` | slike spremljene izjave |
| `subsegment-edit` | uređivanje složene izjave |
| `subsegment-panel` | složena izjava na ekranu |
| `smooth-joins` | glatki spojevi složene izjave |
| `transcript` | prijepis, izbor riječi i pretraga |
| `transcript-db` | prijepis u bazi |
| `transcript-panel` | panel prijepisa |
| `clip-transcripts` | čitanje spremljenih prijepisa |
| `text-cursor` | kursor po riječima teksta |
| `transcribe-jobs` | motor prijepisa kao dodatak |
| `transcribe-queue` | red klipova za prijepis |
| `transcribe-run` | jedan prijepis |
| `stream-transcript` | prijepis dok klip svira |
| `speech-vad` | gdje u tonu ima govora |
| `word-align` | rubovi riječi prema tonu |
| `ctc-align` | polaganje poznatog teksta na govor |
| `letter-align` | vremena slova kao dodatak |
| `letter-times` | vremena slova u pozadini |
| `letter-db` | vremena slova u bazi |
| `wav2vec2` | hrvatski model govora |
| `parakeet-onnx` | Parakeet model govora |

## 10. Pisanje i čitanje OFF-a (20)

| Kocka | Što radi |
|---|---|
| `script` | skripta: blokovi, tekst, rezanje izjave po tekstu |
| `script-db` | skripta u bazi |
| `script-panel` | panel skripte |
| `script-writer-panel` | ekran za pisanje priloga |
| `script-profile` | što redakcija piše: OFF, izjava, stand-up i drugo |
| `script-profile-editor` | uređivanje tog profila |
| `script-draft` | nacrt priče iz skripte |
| `script-export` | skripta za urednika, lektora i MOS |
| `script-files` | zapis skripte u datoteke |
| `text-source-editor` | okvir za pisanje |
| `story-header` | zaglavlje priloga |
| `story-header-view` | obrazac zaglavlja |
| `cue-sheet` | najava priloga za režiju |
| `voice-record` | snimanje mikrofonom |
| `voice-take` | snimke jednog OFF-a |
| `voice-clip` | snimka kao klip |
| `voice-catalog` | snimka u popisu klipova |
| `take-heard` | riječi čute u snimci |
| `read-check` | je li OFF ispravno pročitan |
| `session-readings` | koje je čitanje kojeg OFF-a |

## 11. AI kadrovi i pokrivalice (21)

| Kocka | Što radi |
|---|---|
| `shot-detect` | rezovi i pokreti kamere |
| `shot-analysis` | analiza kadrova klipova |
| `shot-db` | kadrovi u bazi |
| `shot-panel` | panel Video AI |
| `shot-content` | što se vidi, kao dodatak |
| `shot-content-run` | što se vidi u kadrovima |
| `shot-content-db` | što se vidi, u bazi |
| `shot-caption` | rečenica o kadru, kao dodatak |
| `shot-caption-run` | rečenica o svakom kadru |
| `shot-captions` | spremljene rečenice o kadrovima |
| `shot-labels` | oznake kadrova |
| `shot-labels-edit` | uređivanje oznaka |
| `shot-labels-view` | oznake u Postavkama |
| `shot-examples` | primjeri za grupe kadrova |
| `shot-vocabulary` | rječnik onoga što kadar može pokazati |
| `ai-broll` | AI pokrivalice po grupama |
| `broll-suggest` | prijedlog pokrivalica prema tekstu OFF-a |
| `siglip` | model sadržaja slike |
| `florence2` | model opisa slike |
| `translate` | prijevod rečenice |
| `text-translate` | prijevod kao dodatak |

## 12. AI na računalu ili serveru (15)

| Kocka | Što radi |
|---|---|
| `ai-catalog` | koji AI motor radi koji posao |
| `ai-catalog-edit` | uređivanje tog popisa |
| `ai-engines` | radi li motor na ovom računalu |
| `ai-engines-view` | AI motori u Postavkama |
| `ai-features` | AI mogućnosti projekta |
| `ai-features-view` | izbor AI predloška |
| `ai-templates-view` | AI predlošci u Postavkama |
| `ai-settings-view` | kartica AI u Postavkama |
| `ai-place` | AI ovdje ili na serveru |
| `ai-server-view` | AI server u Postavkama |
| `ai-store` | zajednička baza AI znanja |
| `ai-tls` | zaštićena veza s AI serverom |
| `llm-place` | gdje je jezični model |
| `plugin-process` | dodatak kao zaseban program |
| `installed-versions` | što je instalirano i slaže li se |

## 13. Izvoz (12)

| Kocka | Što radi |
|---|---|
| `export-choice` | što gumb Export nudi |
| `export-box` | prozor izvoza |
| `export-launch` | pokretanje izvoza |
| `export-preset` | gotove postavke izvoza |
| `export-templates` | vlastiti predlošci izvoza |
| `export-templates-view` | kartica Export u Postavkama |
| `fcp7-xml` | XML za druge programe montaže |
| `render-unit` | jedan dio priče za render |
| `program-render` | render dijela priče |
| `unit-join` | spajanje dijelova u datoteku |
| `prerender-db` | gotovi dijelovi u bazi |
| `prerender-launch` | pokretanje prerendera |

## 14. Tipke, miš i fokus (17)

| Kocka | Što radi |
|---|---|
| `action-event` | svaka radnja ima istu šifru, s bilo kojeg uređaja |
| `keyboard-shortcut` | katalog tipki |
| `key-intents` | pritisnuta tipka u radnju |
| `key-preset` | izabrani raspored tipki |
| `key-focus` | tipke pripadaju QNC-u, ne sustavu crtanja |
| `key-list` | strelice po popisu |
| `key-row` | strelice po redu gumba |
| `key-cheatsheet` | pregled tipki (F1) |
| `mouse-map` | karta miša |
| `wheel-jog` | kotačić |
| `touchpad` | touchpad |
| `touch-gestures` | dodirni ekran |
| `gesture-steps` | gesta u korake |
| `focus-walk` | Tab kroz panele |
| `panel-focus` | tipke idu panelu u fokusu |
| `panel-map` | gdje je koji panel |
| `list-focus` | fokus u popisu |

## 15. Ploča, paneli i izgled (41)

| Kocka | Što radi |
|---|---|
| `board` | jedna ploča za sve forme: raspored kaže što gdje stoji |
| `editorial-application` | sloj aplikacije Media Assista, Skripta i Storyja |
| `editorial-blocks` | slaganje panela tih formi |
| `editorial-desktop` | osnova prozora tih formi |
| `ai-editorial-layout` | raspored tih formi iz ugovora |
| `right-panel` | desni panel po rasporedu |
| `side-pieces` | logika desnog panela |
| `form-host` | zajednička petlja svake forme |
| `form-pieces` | radnja ide redom kroz dijelove forme |
| `form-look` | izgled forme kao podaci |
| `form-window` | prozor forme |
| `monitor` | monitor |
| `monitor-panel` | panel monitora |
| `monitor-state` | što monitor pokazuje, Auto i On |
| `transport-panel` | play, IN i OUT |
| `media-pool-head` | zaglavlje popisa medija |
| `media-pool-panel` | popis medija |
| `media-card` | kartica klipa i mreža kartica |
| `media-overlay` | mediji u prozoru preko forme |
| `clip-row` | jedan klip u popisu |
| `pool-tabs` | kartice popisa medija |
| `pool-tabs-panel` | kartice popisa na ekranu |
| `pool-marks` | kvačice na klipovima |
| `pool-pointer` | klip pod mišem |
| `action-bar-panel` | red gumba |
| `status-line` | statusna poruka s poveznicom |
| `shell-footer` | donja traka prozora |
| `title-bar` | naslovna traka |
| `notice` | upozorenje i pitanje kao podaci |
| `alert` | upozorenje |
| `choice-box` | izbor |
| `confirm-dialog` | da ili ne |
| `ui-kit` | gumbi, polja i redovi |
| `desktop-theme` | boje i mjere |
| `theme-styles` | izgled svake kocke iz teme |
| `ui-text` | svi natpisi, hrvatski i engleski |
| `paint-pace` | kada se ekran crta |
| `app-mark` | QNC znak |
| `window-front` | dovodi prozor naprijed |
| `location-field` | polje lokacije |
| `location-field-view` | polje lokacije na ekranu |

## 16. Postavke (13)

| Kocka | Što radi |
|---|---|
| `settings-board` | forma Postavke |
| `settings-block` | zajednički izgled svih postavki |
| `settings-form` | polja iz opisa |
| `settings-rows` | redovi postavki |
| `settings-switches` | kvačice |
| `settings-path` | čitanje i upis jedne postavke |
| `user-settings` | postavke korisnika računala |
| `user-settings-view` | kartica Korisnik |
| `locations-view` | lokacije |
| `card-readers-view` | čitači kartica |
| `incoming-view` | Incoming |
| `ingest-orchestrator-view` | izbor orkestratora |
| `tray-settings-view` | tray |

## 17. Tray, wizard i pokretanje aplikacija (26)

| Kocka | Što radi |
|---|---|
| `tray` | ikona u traci sustava |
| `tray-menu` | što izbornik traya pokazuje |
| `tray-mode` | način rada traya |
| `wizard-db` | gotovi koraci u bazi |
| `wizard-flow` | gdje je priča na putu |
| `wizard-open` | otvara sljedeću formu |
| `wizard-steps` | koraci puta |
| `wizard-text` | natpisi wizarda |
| `ai-open` | otvara sljedeći program |
| `desktop` | zajednički prozor svih aplikacija |
| `desktop-entry` | aplikacija koju taj prozor može primiti |
| `desktop-tabs` | koje se aplikacije vide u traci |
| `shell-desktop-api` | kako se forma ugrađuje u taj prozor |
| `app-registry` | popis aplikacija |
| `application-catalog` | katalog aplikacija |
| `application-selection` | izbor aplikacija projekta |
| `application-sequence` | redoslijed aplikacija projekta |
| `ma-script-desktop-adapter` | MA Script unutar zajedničkog prozora |
| `media-assist-audio-desktop-adapter` | MA Audio unutar zajedničkog prozora |
| `media-assist-audio-ai-desktop-adapter` | AI Media Assist unutar zajedničkog prozora |
| `media-assist-video-desktop-adapter` | MA Video unutar zajedničkog prozora |
| `s-story-desktop-adapter` | S-Story unutar zajedničkog prozora |
| `story-desktop-adapter` | Story unutar zajedničkog prozora |
| `contracts` | provjera ugovora |
| `dev-diagnostics` | razvojni zapisi |
| `workstation-identity` | koje je ovo računalo |

## Programi (`apps/`, 16)

- Forme: `qnc-ingest`, `qnc-project`, `qnc-media-assist-audio-ai` (izjave), `qnc-ma-script`, `qnc-media-assist-audio`, `qnc-media-assist-video`, `qnc-s-story`, `qnc-story`, `qnc-story-header-form` (više je nitko ne otvara).
- QNC-AI: `qnc-ai-tray`, `qnc-ai-card-ingest` (prozor uvoza), `qnc-ai-projects`, `qnc-ai-settings`, `qnc-ai-admin`, `qnc-ai-ask`.
- `qnc-app`: jedan prozor koji može primiti sve aplikacije.

## Radnici i alati (`tools/`, 30)

- Radnici: `qnc-ingest-worker`, `qnc-card-ingest-run`, `qnc-player-runner`, `qnc-program-output-host`, `qnc-prerender`, `qnc-export`, `qnc-ai-server`.
- Dodaci: `qnc-decoder-ffmpeg`, `qnc-format-sony`, `qnc-transcribe-parakeet`, `qnc-transcribe-parakeet-dml`, `qnc-transcribe-wav2vec2`, `qnc-transcribe-nemotron`, `qnc-transcribe-whisper`, `qnc-align-wav2vec2`, `qnc-shot-content-siglip`, `qnc-shot-caption-florence`, `qnc-translate-opus`, `qnc-ai-store-program`.
- Alati i provjere: `qnc-ai-pack`, `qnc-app-catalog`, `qnc-camera-catalog`, `qnc-newsroom-sheet`, `qnc-nemo-transducer`, `qnc-versions`, `qnc-conformance`, `qnc-player-acceptance`, `qnc-decoder-acceptance`, `qnc-release-check`, `qnc-dev-diagnostics-app`.
