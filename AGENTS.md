# QNC-AI - zakon repoa

QNC-AI je samostalna aplikacija: AI wizard koji novinara vodi od kartice do exporta
(`docs/01-wizard-plan.md`). Kod kocki koje vec postoje u QNC-u kopira se ovamo za samostalni rad.

## 1. Odnos prema QNC-u

- QNC i QNC-AI nemaju nikakve veze (korisnik 2026-11-11). QNC-AI ne dohvaca nista iz QNC-a
  (nema git ovisnosti) i u radu ne koristi nista iz mape QNC-a: svoj korijen (ova mapa), svoja
  `data/` (postavke racunala, baze, privremeni JSON kartica), svoji `catalogs/` i `contracts/`.
- Kocka QNC-a koja treba wizardu kopira se u `crates/` (isti naziv, kod s oznake QNC-a) i od tada
  je kocka QNC-AI-a; mijenja se ovdje. Svako kopiranje zapisuje se u odjeljku 4: sto, s koje
  oznake, zasto.
- Zamrzavanja iz `AGENTS.md` QNC-a ne vrijede za QNC-AI. Nacela vrijede:
  - baza je jedina istina i ona je u QNC-AI-u; dok prica nema projekt, ono sto je procitano s
    kartice je privremeni JSON u `data/cards/`;
  - forma je samo raspored; sve sto radi je u kockama s jednom odgovornoscu;
  - svaki natpis ima sifru u rjecniku: wizardov u `contracts/wizard-text`, kopiranih kocki u
    `contracts/text`; engleski je osnovni jezik;
  - testovi, mjerenja i probe nikad ne pisu u stvarni projekt, kartica je samo za citanje;
  - samo Rust, bez Pythona.
- Projekt koji wizard napravi je obican QNC projekt: QNC ga moze otvoriti.

## 2. Odluke korisnika

- 2026-11-11: opcija B, zaseban repo; kocke QNC-a se smiju koristiti i mijenjati ovdje.
- 2026-11-11: wizard radi i na laptopu, ne trazi nista vise od QNC-a.
- 2026-11-11: pokrivalice po ponudi, korisnik bira i postavlja ih markerima ili Sync/B-rollom.
  Automatsko pokrivanje mozda kasnije, nije prioritet.
- 2026-11-11: AI server nije obavezan; moze biti samostalni lokalni server bez QNC-a.
- 2026-11-11: wav2vec2 ParlaSpeech se koristi bez obzira na nenavedenu licencu.
- 2026-11-20: Tray (`apps/qnc-ai-tray`, `contracts/wizard-text`) i Ingest Wizard
  (`apps/qnc-ai-card-ingest`, pozadinski radnik `tools/qnc-ingest-worker`) su samostalni projekti
  i ZAKLJUCANI su (commit ba707ca). Ne mijenjaju se bez izricitog korisnikova otkljucavanja koje ih
  imenuje. Kocka koju dijele s drugim formama (npr. `qnc-transcribe-run`, `qnc-sound-range`,
  kocke u QNC-shared) mijenja se samo ako se time ne mijenja rad traya i Ingest Wizarda; inace
  stati i pitati.
- 2026-11-20: AI Media Assist vracen na kod od 2026-11-19 12:00 (commit 810e1b6, u QNC-shared
  10462cb); rad poslije podne (slozene izjave, potpisi, prozor izjave 10 %) ostaje u povijesti.
- 2026-11-22: korisnik je odlucio nastaviti razvoj u QNC-AI (ne u QNC-pro) i OTKLJUCAO tray i Ingest
  Wizard (`apps/qnc-ai-tray`, `apps/qnc-ai-card-ingest`, `tools/qnc-ingest-worker`). Plan: ispraviti
  greske iz audita (`QNC-pro/docs/08-cjeloviti-audit-qnc-ai-2026-11-22.md`, odjeljak 12) i prenijeti
  iz QNC-pro ono sto je ondje bolje (citanje samo iz kopije, evidencija kartica).

## 3. Rad

- Commit po zavrsenom koraku (testovi prolaze, zapis ovdje i u `docs/razvoj/GGGG-MM-DD.md`),
  push na GitHub na kraju bloka rada. Force push samo uz izricitu dozvolu.
- Izolirani korijen za probu: `cargo run -p qnc-wizard-flow --example iso_root -- <QNC> <novi>`
  (kopija registra i baze aktivnog projekta), zatim `QNC_ROOT=<novi>`.

## 3a. Pravila ponasanja

Ovo je opis sto aplikacija radi, ne povijest (korisnik 2026-11-25: "da si u Agents.md pisao
pravila, sad ne bi trebao raditi audit"). Prije promjene ponasanja najprije se mijenja pravilo
ovdje, pa kod. Sto kod danas radi drukcije stoji na popisu za odluku u
`docs/razvoj/2026-11-25-audit-aplikacije.md`; to nisu pravila dok ih korisnik ne odluci.

### Opca

- Baza projekta je jedina istina. Svaki upis ide kroz vlasnika tablice i posrednika baze
  (`qnc-db-broker`); nijedna forma ni pomocni program ne pise SQL mimo njih. Kartica i izvor su
  samo za citanje.
- Projekt pripada korisniku koji ga je napravio (vlasnik u `project_owner`). Samo vlasnik smije
  vratiti projekt na raniji trenutak ili ga obrisati.
- Forma je samo raspored; sto radi je u kocki s jednom odgovornoscu. Logika, citanje datoteka i
  stanje rada ne zive u formi ni u egui memoriji.
- Svaka radnja ima sifru u katalogu tipki i ide istim putem s bilo kojeg uredaja (tipka, gumb,
  mis, touchpad). Svaka radnja koju korisnik pokrece ima tipku. Mis i geste daju se kartom
  (`contracts/input/*.json`), ne kodom panela.
- AI mogucnost koju projekt nema ne radi ni kroz gumb ni kroz tipku ni kroz katalog.
- Natpisi su sifre rjecnika; engleski je osnovni jezik.

### Tipke i geste (svaki panel isto)

- Obicna tipka radi odmah; Ctrl+ uzima kontrolu nad necim sto postoji (IN, OUT, M, slot, A1/A2);
  Shift+ dodaje; Alt+ skace.
- Desni klik = Ctrl+ (uzima ono na sto pokazuje). Lijevi klik postavlja playhead; dok je nesto
  uzeto, sprema kao Enter. Povlacenje vuce samo uzeto. Kotacic = strelice lijevo/desno,
  Ctrl+kotacic = Ctrl+strelice.
- Enter potvrduje ono sto je uzeto na panelu u fokusu. Esc odustaje od onoga sto nije zapisano
  i zatvara prozor. Delete brise samo uzeto. Backspace je Undo, Shift+Backspace Redo.
- Tipke djeluju samo na panel u fokusu. Tab/Shift+Tab hoda panelima po redu iz rasporeda forme;
  klik u panel daje mu fokus.
- Timeline i njegov zoom imaju iste radnje; zoom je samo uvecani isjecak.

### Model reza i zoom (korisnik 2026-11-26, cvrsto)

- Osnovna montaza radi se misem: desni klik uzima (Ctrl+), lijevi klik sprema i stavlja playhead,
  povlacenje i kotacic pomicu uzeto. Tipke nose iste akcije.
- Svaki kadar nosi svoj IN i OUT. Spoj dva kadra je M marker (OUT prije = IN poslije), za sliku i
  ton. Slot je prostor izmedu dva M markera. Source klip je slot bez susjeda (globalni IN/OUT).
- Na rezu se uredjuju cetiri stvari:
  - slot (ripple): rub slota se pomice, slot raste ili se skracuje, slotovi iza se pomaknu
    (u Storyju razliku na kraju upije zadnji slot);
  - M marker (roll): slot raste koliko se susjed skrati, ostali stoje;
  - slika: J/L slike; ton (A1, A2): J/L tona. J/L slike i tona rade jednako: L je produzetak
    kraja klipa prije reza, J raniji pocetak klipa poslije reza.
- Zoom ima uvijek tri prozora koji stoje: lijevi je IN slota, srednji player za pregled, desni
  OUT slota. Player je tamo gdje je playhead: nista uzeto, u sredini; klik na lijevu sliku seli
  player u lijevi prozor (IN se pomice, srednji drzi gdje je IN bio), klik na desnu u desni; klik
  na srednji pusta uzeto. Prozor s playerom nikad nije zasivljen, druga dva jesu; ono sto se
  pomice je crveno. Source timeline ima samo sliku (IN i OUT izjave).
  Story i slozena izjava (korisnik 2026-11-26): klip je IN - SLOT - OUT; slot je njegovo
  trajanje (TC IN do TC OUT). Klipovi jedan do drugoga: IN-slot-OUT/IN-slot-OUT/IN-slot-OUT.
  M marker nije zaseban objekt nego naziv za spoj OUT/IN dvaju klipova; u zoomu ga crtamo kao
  veliko polje koje se lako odabere. Promjena IN-a ili OUT-a klipa mijenja samo njegovu duljinu
  (susjedi zadrzavaju svoju i pomaknu se); promjena spoja OUT/IN (M) mijenja duljinu oba klipa.
  Zoom pokazuje jedan klip u najvise tri slike (korisnik 2026-11-27: "maximalno 3 slike"):
  `[IN] [SLOT] [OUT]`. U sredini je slot (player, ispod njega jedna traka trajanja). Kad je uzet
  rub susjeda (OUT klipa prije, IN klipa poslije), njegova slika stoji u lijevom, odnosno desnom
  prozoru umjesto IN-a ili OUT-a. Isti zoom otvara desni klik u klip i uzimanje ruba (Ctrl+I/O,
  desni klik na oznaku). M je par OUT/IN, crtan kao traka na vanjskom rubu, samo gdje susjed
  postoji (bez pauze).
  Klik na sliku uzima taj rub, klik na traku M taj spoj (roll), klik na slot pusta uzeto (player).
  Trake tona A1/A2 ispod para su ton tog spoja (J/L tona).
  Traka trajanja na timelineu oznacava vrijeme (korisnik 2026-11-26): klik ne vodi na IN po
  lijevoj ni na OUT po desnoj strani. Lijevi klik bira slot i stavlja playhead gdje je kliknut,
  desni klik (Ctrl+) uzima slot cijeli, povlacenje ga pomice; IN i OUT uzimaju se na njihovim
  oznakama (desni klik u zoni oznake), Ctrl+I/O i u zoomu. Player je u prozoru onoga sto
  se mijenja; samo odabrano je crveno, ostalo sivo. Desni klik u slot otvara zoom tog klipa.
- Desni klik unutar slota, dalje od oznaka, otvara zoom bez uzetog (Ctrl+E): playhead ostaje,
  player u sredini je aktivan (uokviren). Desni klik u zoni oznake (crveno) uzima oznaku.
- Zoom je uvecani dio timelinea: iste geste i iste akcije na source timelineu, Wrap redovima i
  slozenoj izjavi.
- Prozor preko forme ima svoje tipke, iste u svakoj formi: dok je otvoren, tipke forme ne rade.
  Povijest projekta (Ctrl+Shift+H): strelice biraju, Enter vraca, Esc zatvara.

### Story i S-Story

- Klasican timeline s dvije trake: segmenti su V1/A1, pokrivalice V2/A2. Sto se radi na V2 ne
  mijenja V1 ni A1.
- A1 je kontinuirani govor price (segmenti Ton i Off) i zakljucan je: ne pokriva se i ne reze.
  Program je flat, nepromjenjive duljine: nijedna radnja markera ni slota ne mijenja duljinu.
- M marker postoji samo na sloju pokrivalica. M je OUT kadra prije i IN kadra poslije. Spoj dva
  segmenta nije M.
- Slot je prostor izmedu dva M markera i kontejner je: pokrivalica se ugnjezduje u slot i nikad
  ga ne brise; brisanje pokrivalice ostavlja prazan slot. Pokrivalica se mijenja Overwriteom.
- Prazan slot se ne brise sam, ali se MOZE obrisati: odlazi sa svojim IN/OUT-om, OUT prije i IN
  poslije spoje se u jedan M, slotovi iza se pomaknu naprijed (samo V2).
  Brise se Deleteom na izabranom ili uzetom praznom slotu, jedan korak Undo. Zadnji slot ostaje
  (zavrsava s pricom); ako zadnji slot ima pokrivalicu, ona zadrzava duljinu, a oslobodeni
  prostor na kraju postaje prazan slot. Slot s pokrivalicom se ne brise.
- U slotu je traka koja pokazuje trajanje (i u praznom slotu: tanka traka na dnu videa, obrub u
  boji duljine, s duljinom). Klik na nju selektira slot, Ctrl+klik i desni klik ga uzimaju.
  Klik iznad trake postavlja playhead. Preko filmstripa traka se vidi pod misem ili kad je slot
  izabran, kao traka pokrivalice.
- Lead-in i lead-out stoje uz prvi i zadnji segment, i u Storyju i u S-Storyju.
- Undo, Redo i povijest projekta (Ctrl+Shift+H) idu iz dnevnika projekta.

### Izjave

- Izjava je zapis u bazi projekta (`virtual_shots`, slozena s dijelovima). Sto se na izjavi
  uredi i potvrdi (Enter, Spremi, pustena oznaka) zapisuje se u taj zapis: klip, IN, OUT i spoj
  svakog dijela, sve odjednom ili nista. Pauza, J/L i A1 dijela izjava ne cuva.
- Uz otvorenu slozenu izjavu tipke idu njoj samo dok je ona ono sto stoji na mjestu source
  timelinea.

- Ingest podaci su izvorni, projektni podaci su projektni (korisnik 2026-11-30): izvorna izjava
  ostaje u bazi ingesta kakva je napravljena; sve sto se na njoj kasnije promijeni (u Scriptu:
  skracenje po rijecima, dijelovi, spojevi) zapisuje se u bazu projekta. Blok scenarija zato drzi
  svoju kopiju IN/OUT-a i dijelova izjave; iz izjave cita samo potpis.
- Prijepis se ne ureduje na izvornom materijalu ingesta (korisnik 2026-11-30: "sve promjene se
  zapisuju u projekt bazu, ne u Ingest bazu"): prijepis u bazi kartice ostaje kakav je ingest
  napravio; ponovni prijepis, ispravak hrvatskim modelom nakon nastanka projekta, brisanje i svaka
  druga promjena prijepisa pisu se samo u bazu projekta.
- Izjava se ne sprema bez imena onoga tko govori (korisnik 2026-11-30: "izjava se ne moze kreirati
  bez potpisa"); uloga smije ostati prazna. Dio slozene izjave ne pita potpis (potpis je izjavin).
- Obrisano je obrisano (korisnik 2026-11-30: "u projektu kad se izbrise nesto, onda je to izbrisano,
  samo ga undo ili history mogu vratiti"): obrisanu izjavu vracaju samo Undo i povijest projekta.
  Izjava napravljena ponovo je nova, svjeza iz izvornog klipa: ne uzima sifru obrisane ni ista sto je
  iz obrisane nastalo (blok scenarija, njegov tekst, rezovi). Nova izjava ceka kao svaka nova.
  Brisanje izjave brise i blokove scenarija koji su iz nje nastali (jedan korak Unda scenarija).
  Undo izjava koji izjavu vrati, vraca i te blokove kad je njihovo brisanje zadnji korak scenarija;
  inace ih vraca Undo scenarija ili povijest projekta. Redo koji izjavu opet obrise, brise i blokove.
- Undo i Redo izjava (korisnik 2026-11-30): dodavanje izjave (s potpisom, jedan korak), brisanje,
  fino podesavanje, dijelovi i potpis su koraci dnevnika projekta. Backspace i Shift+Backspace dok je
  tipkovnica na panelu Izjave vracaju i ponavljaju zadnji korak izjava; obrisana izjava vraca se s
  potpisom, dijelovima i slikama. Slike izjave i izjave kopirane iz baze kartice nisu korak. Svaki
  korak se vidi u povijesti projekta (Ctrl+Shift+H).
- Potpis postojece izjave se ureduje (korisnik 2026-11-30): gumb "Potpis" u zaglavlju source
  timelinea, aktivan kad je izjava izabrana, otvara isto pitanje potpisa s onim sto izjava ima;
  Spremi pise samo potpis (ime je obavezno), jedan korak Unda. IN/OUT, slike i oznake ostaju.
- Izjava iz poola ulazi u scenarij kao vrsta bloka koju profil scenarija imenuje (`statement`),
  inace prva vrsta klipa koja pokazuje prve i zadnje rijeci, inace prva vrsta klipa.

### Forma Script (korisnik 2026-11-30, raspored po logici citanja)

- Odozgo prema dolje: traka (radni naziv, odobreno, duljina, preostalo; dokumenti koji izlaze iz
  scenarija); najava voditelja iznad priloga, izvan njega; prilog (OFF-ovi i izjave, red po red);
  red gumba (lijevo naredbe, desno vrste: najava, OFF, izjava i ostale iz profila); na dnu, gdje
  druge forme imaju source timeline, okvir u kojem se tekst pise i ureduje.
- Okvir pisanja je nizak (oko 150 tocaka, najvise 30 % visine): prilog iznad njega ima prednost. Broj
  rijeci i priblizno trajanje citanja stoje u retku iznad teksta, uz naslov; ispod teksta nema nicega.
- Zaglavlje priloga se u Scriptu ne crta (osim radnog naziva); popunjava se u svojoj formi.
- Izjava ima lijevo oznaku, trajanje, timecode od-do s duljinom (slozena izjava: redak za svaki dio),
  naziv klipa i potpis; desno samo tekst.
- Okvir pisanja OFF-a je podijeljen: tekst OFF-a i dio za zelje ili upit za pokrivalice. Dok se pise
  OFF, dio za pokrivalice se ne vidi. Otvara ga i skriva gumb "Pokrivalice" na desnoj strani retka
  naslova okvira (tocka uz naziv kad je nesto upisano); otvoren stoji desno od teksta, okvir ne mijenja
  visinu. Upisano se sprema s tekstom OFF-a.
- Novinarov obrazac nema desnu stranu s napomenama: kadrovi i napomene (ono sto ide uredniku i
  lektoru) su prostor ispod teksta OFF-a ili izjave koji se otvara i zatvara. Desno od teksta
  OFF-a stoje samo pokrivalice (predlozene ili prihvacene), kad ih ima.
- Izjave koje cekaju su uski stupac desno od priloga; nema ga kad nijedna ne ceka.
- Naredba "Slozi kostur" (lijevo u redu gumba) stavlja sve izjave koje cekaju u prilog, redom kojim
  cekaju, iza izabranog bloka ili na kraj; OFF-ove izmedu njih pise novinar.
- Zeljeni kadrovi OFF-a su ono sto novinar upise i kategorije pokrivalica izabrane s popisa onoga
  sto je SigLIP zapisao o kadrovima projekta; oboje ide u isti zapis bloka.
- Rijec obrisana u tekstu izjave rezana je iz slike i zvuka. Rez ne stoji na vremenu koje rijeci daje
  prijepis nego na tisini zvuka uz njega: rez koji padne u glas ide na najblizu tisinu (najvise 1/12 s,
  pri istoj udaljenosti dalje od rijeci koja ostaje, da su joj pocetak i kraj cijeli) i zadrzava jednu
  sliku tisine kao dah izmedu rijeci; rez koji je vec u tisini ostaje, s pauzom kakvu je govornik
  napravio. Tisina se cita iz spremljenog vala A1 klipa; bez vala rez ostaje na vremenu rijeci.

### Ingest, tray, AI

- Tray i projekt rade po postavkama projekta: kartica se kopira, link je samo za breaking news.
- Wizard je samo prozor ingesta (korisnik 2026-12-01: "forma ne radi nista, ona je samo UI"): kad je
  kartica kopirana i AI prijepis gotov, prozor Wizarda se zatvara, izbacena kartica ili ne. Sve ostalo
  (filmstrip, valovi, AI kadrovi, sadrzaj) radi pozadinski radnik. U Breaking newsu se prije zatvaranja
  otvara forma (AI Media Assist), cije zaglavlje pokazuje taj rad ("Rad u pozadini" s postotkom, klik
  otvara trake po funkciji). Baza bez upisanog naziva dobiva naziv po kameri i vremenu.
- Nijedna forma ne radi nista, forme su samo UI (korisnik 2026-12-01; "mozda jednom montazu preuzme
  AI iz prompta"): sve sto se radi mora raditi i bez prozora. Automatski ingest kartice ili
  direktorija (citanje kartice u bazu, predaja klipova uvozu, izbacivanje kartice, otvaranje forme
  Breaking newsa, indeks kartice) radi program bez prozora `qnc-card-ingest-run`, koji pokrece tray
  uz prozor Wizarda; ostalo pozadinski radnik. Prozor Wizarda cita napredak, prima naziv baze, X
  funkcije i Odustani, i zatvara se kad mu program javi da su klipovi kopirani i prepisani. Zatvoren
  ranije, nista ne staje.
- Forma je daljinski upravljac (korisnik 2026-12-01): smije imati gumbe i prikaz poruka; gumb samo
  poziva radnju kataloga tipki; forma nema procesa i nista ne radi sama. Sve rade radnici.
- AI model koji je sporiji od SigLIP-a (oko 0,45 s po slici) se ne uvodi (korisnik 2026-11-25).
- Prijepisu ide samo zvuk u kojem Silero VAD nade govor (AI katalog racunala `vad`); racunalo bez
  njega koristi prag glasnoce prema sumu klipa. VAD govorom smatra i glas u pozadini i djecu.
- Ispravak prijepisa hrvatskim modelom ne kvari ono sto je grubi model dobro cuo (korisnik
  2026-11-30): broj koji je grubi model ispisao u vise rijeci ostaje ispisan (fini ga pise
  znamenkama kao jednu rijec preko vise njih); dvije rijeci koje fini model slijepi ne prepisuju
  jednu od njih; rijec koju fini model doda unutar vremena rijeci prije nje dijeli s njom to vrijeme
  (nijedna rijec retka ne lezi unutar druge). Znamenke za jednu grubu rijec i dalje je ispravljaju.
- Fini prolaz prijepisa je posao ingesta (korisnik 2026-11-30: "ako wav2vec moze napraviti popravke
  prije nego zatrebaju korisniku, to je idealno"): pozadinski radnik, kad je svaki klip grubo prepisan
  i kopija, valovi i filmstripovi su gotovi, sam ispravlja prijepis hrvatskim modelom, dio po dio, uz
  AI korake (nijedan korak ga ne ceka) i ne zavrsava dok ima sto ispraviti. To je proizvod ingesta u
  bazi u kojoj radnik radi. Dio koji je hrvatski model vec cuo ne slusa se ponovno ni pri Dodaj izjavu
  ni pri dvokliku na rijec.
- Hrvatski prijepis radi jedan model sam (korisnik 2026-11-30: "neka bude jedini prijepis za hrvatske
  projekte"): AI katalog racunala imenuje motor koji jezik cuje sam (`transcribe.alone`, za `hr`
  NVIDIA FastConformer-Hybrid, Transducer izlaz). Projekt na tom jeziku dobiva svaki prijepis od
  njega (ingest, red prijepisa, prijepis dok klip svira, snimka OFF-a); finog prolaza i ispravka
  drugim modelom tada nema, ni u radniku ni u formi ni pri Dodaj izjavu. Jezik bez takvog motora
  radi kao prije (grubi pa fini). Model koji katalog imenuje mora biti na racunalu; nista ga ne
  zamjenjuje.
- AI motori su u zajednickom AI direktoriju racunala; mjesto rada (lokalno ili AI server) je
  postavka racunala, AI mogucnosti projekta su iz AI templatea izabranog pri kreiranju projekta i
  u pokrenutom projektu se ne mijenjaju.

### Odluke korisnika 2026-11-29 (pravilo doneseno, kod jos nije promijenjen)

Odluke nakon pregleda cijelog koda (`ARCHITECTURE.md`, `AUDIT_PLAN.md` poglavlje D). Ovo su pravila;
gdje kod danas radi drukcije, to je posao iz `AUDIT_PLAN.md`, ne iznimka. Gdje se ova pravila ne slazu
s ranijim tekstom ovog odjeljka, vrijede ova.

- Delete brise izabrano ili uzeto. Backspace uz izabrani objekt (pokrivalica, marker, slot s
  pokrivalicom) vraca taj objekt kroz njegovu povijest; inace je Undo u vremenu.
- Undo dok je oznaka IN ili OUT uzeta vraca samo tu oznaku; Esc vraca obje.
- Strelica pomice jednu sliku po pritisku (drzana tipka se ne ponavlja).
- Panel se bira izravno: F2 pool, F3 monitor, F4 prijepis, F5 izjave, F6 source timeline, F7 segmenti
  (F1 je pomoc), i Ctrl+Shift+strelice za panel u tom smjeru. Alt/Tab + strelice se ukidaju. Enter bez
  icega uzetog ne radi nista.
- Slot je prostor izmedu dva M markera, M je alias za OUT/IN. Tri podesavanja: IN ili OUT mijenja
  duljinu slota; M produljuje ili skracuje sebe i susjedni klip; cijeli slot uzet pomice oba markera u
  smjeru pomaka. Kad IN ili OUT promijeni duljinu slota u Storyju, razliku uzima prvi prazan slot iza,
  a ako ga nema, zadnji slot.
- Zoom ima mogucnosti timelinea profesionalnog softvera za montazu (ripple, roll, slip, slide, J/L slike
  i tona, razina tona), bez biranja alata: sto se radi odreduje ono na sto se klikne u zoomu (slika IN
  ili OUT, traka M, traka slota, traka tona, linija razine). Uvijek tri prozora, i za slot pomaknut
  cijeli (IN slota, player, OUT slota; oba ruba crvena) i za liniju razine (slike ostaju, mice se linija).
- Izbor u Postavkama (svaki je postavka, ne kod): je li A1 Storyja zakljucan (zakljucan: spoj segmenata,
  roll spoja, J/L spoja, trim i slip segmenta samo u S-Storyju); sprema li lijevi klik uz uzeto kao
  Enter (ista postavka kaze sprema li se oznaka povucena misem pri pustanju); sto player radi kad
  nestane zvucni uredaj (stati s greskom ili nastaviti samo sa slikom); koliko se cuva povijest projekta.
- Povijest projekta nestaje s projektom. Izmjena i njezin zapis u povijesti zapisuju se zajedno ili
  nikako. Izjave kopirane iz baze kartice su prvi zapis povijesti projekta. "Samo vlasnik vraca projekt"
  je pravilo sucelja.
- Baza projekta je uvijek WAL.
- Nakon Entera na podesenoj izjavi prikaz se cisti kao kod nove; Ctrl+klik na karticu izjave je ponovno
  aktivira, Esc je vraca u neaktivno stanje.
- Raspored forme (velicine panela, otvoreni tab, polozaj prozora zooma) cuva kocka rasporeda po
  korisniku i formi u mapi korisnika; u egui memoriji ostaju samo zastavice jednog povlacenja.
- Zvucna podloga Synca nosi krizanja i krivulje A1 price (sredivan ton ostaje zapamcen).
- Rez, Smooth i Blic su stanje M markera, postavljeno naknadno.
- Jedan projekt smije kopirati s vise kartica: svaka kartica ima svoju mapu ispod `original` i `proxy`.
- Izvor bez serijskog broja (Incoming, mapa mreznog citaca, baza kao izvor) je dopusten; koji izvor
  smije bez serijskog odlucuje jedna kocka.
- Neuspjeli ffprobe klipa pokusava se tri puta, zatim se pita korisnika.
- "Zaustavi sve, pa Obrisi" brise samo baze ciji uvoz nije dovrsen. Baza s klipovima od kojih se
  odustalo dolazi do "Gotovo", prikazano kao zavrseno s greskama.
- Tray je stalan: svako iskljucivanje trazi potvrdu. Forme otvorene nakon ingesta ne gase se sa
  "Zaustavi sve" ni s izlazom iz traya; gase se samo radnici.
- Svaka kartica je zaseban proces: izbacivanje jedne ne smije ukloniti citac dok je u njemu druga.
- Export radi dalje nakon zatvaranja forme i javlja kraj porukom. Uz isprepleteni export prerender radi
  medukorake, da Express i preview budu brzi.
- Rezultat finog (hrvatskog) prolaza prijepisa vidi se tek kad je gotov. Najkraci kadar i razmak u
  analizi kadrova zadaju se u sekundama.
- AI server je u kuci ili na laptopu za teren; najvise 4 racunala odjednom.
- Bez podataka zaglavlja nema projekta, bez projekta nema MA Scripta (na bazi kartice samo obrazac
  zaglavlja).
- Obrazac zaglavlja priloga je overlay MA Scripta, ne zaseban program (korisnik 2026-12-01): "Idi na
  Script" otvara MA Script; dok je aktivna baza kartice bez korisnikove price, preko Scripta stoji
  obrazac. Potvrda pravi projekt i Script nastavlja na njemu; Odustani zatvara MA Script, nista ne
  nastaje.
- MA Script radi samo s tekstom (OFF, izjave, ispravke urednika i lektora): u njemu se ne snima, ni
  gumbom ni tipkom. MA Audio cita, snima i ureduje OFF (snimka bloka, citanje cijele price, klip kao
  snimka OFF-ova). Karaoke prikaz teksta za citanje u MA Audiju jos nije izveden.
- Sirova snimka OFF-a (`_recording_<n>.wav`) prazni se nakon uspjesnog rezanja. Vrste elemenata cue
  sheeta dolaze iz profila scenarija.
- Klijent playera drzi jednu trajnu vezu; svaki odgovor nosi broj svog zahtjeva.

### Postavke montaze (korisnik 2026-11-29, cvrsto)

- Cilj: novinar koji ne poznaje montazu, precace ni makroe izabere pripremljeni predlozak i samo
  osnovnim, opce poznatim tipkama ili misem dobije tehnicki ispravnu montazu. Postavka je alat za
  ubrzanje rada, ne mjesto istine.
- Baza je jedina istina: vrijednost iz postavke se pri nastanku onoga na sto se odnosi (rez, spoj,
  pokrivalica, izjava) uzme ili ne uzme i ZAPISE u bazu projekta. Sto je zapisano, vise ne ovisi o
  postavci; kasnija promjena predloska ne mijenja vec montirano.
- Parametri montaze (koliki J i L tona, koliko slika pretapanja tona, duljine Smootha i Blica, razine
  A2, trajanje potpisa i slicno) su dio Naprednih postavki predloska projekta, podijeljeni u grupe, i
  njima se slazu vlastiti predlosci. Osobni izbori montazera (kako radi klik, koliko slika ima zoom)
  su u tabu Korisnik.
- Kocka koja stvara rez, spoj ili pokrivalicu sama uzima zadanu vrijednost iz postavki projekta; forma
  i korisnik je ne moraju znati. Sto korisnik zatim rucno promijeni, vrijedi.
- Zakljucani (sistemski) predlosci su tehnicka osnova i nemaju pomocnika: svaki pomocnik montaze u
  njima je iskljucen (0 slika, bez zadanog spoja). Pomocnici se ukljucuju samo u vlastitim predloscima,
  koji se rade na osnovi zakljucanih. Pomocnik koji predlozak ne navodi je iskljucen (nije greska).
- Pomocnici se zadaju u slikama timecodea (1/25 s, u NTSC-u 1/30 s): ista vrijednost znaci isto
  trajanje u 50i i u 50p prici (prica od 50 ili 60 slika u sekundi uzima dvije slike za svaku).
- Montaza je uvijek u stopi izvornog materijala (50p materijal se montira sliku po sliku); izvoz je
  zasebna stvar: nekad 50p, nekad 50i. Montaza se zbog izvoza ne ogranicava (nema pravila parne
  slike ni dvostrukog koraka). Sto izvoz u 50i treba da bi rez bio na granici slike, radi izvoz.
- Standard: projekti su 50i; projekt 50p se izvozi kao 50i (NTSC: 60i). Vijesti imaju blage prijelaze;
  breaking news je ista vrsta priloga, samo se mora napraviti brzo.

### Recepti (Skills) (korisnik 2026-11-29, smjer; nista jos nije izvedeno)

- Recept je niz radnji kataloga s parametrima, zapisan kao datoteka (opis, koraci, dopustene radnje),
  koji izvrsava jedan izvrsitelj: sljedeci korak tek kad je prethodni zapisan, cijeli recept jedan korak
  Unda. Agent je samo jos jedan "uredaj": ide istim putem kao tipka, gumb i mis, kroz vlasnike tablica.
- Dvije vrste, isti izvrsitelj: recept bez AI-ja (parametri iz predloska; to su pomocnici i makroi) i
  recept s AI-jem (izbor izjave, kadra ili mjesta reza donosi jezicni model citajuci prijepis i oznake
  kadrova; model ne dira bazu, predlaze radnje). Recept s AI-jem najprije pokaze plan, izvrsi ga na
  potvrdu.
- Novinar ne pise upit: bira gotov predlozak naredbe s popisa (vezan uz nase makroe) i po potrebi upise
  samo ono sto nedostaje (trajanje, ime). Predlosci naredbi su datoteke, ne kod.
- AI recepata radi lokalno: na laptopu ili na malom edge uredaju (npr. NVIDIA Jetson Orin Nano) kroz
  AI server racunala. Nista ne ide u oblak. Zato AI naredbe biraju medu onim sto je receno (recenice
  i rijeci prijepisa s vremenima), ne pisu novi tekst: pretraga po smislu i poredak po pravilima
  (granica recenice, trajanje, govornik u kadru, cist ton); odluku potvrduje novinar.

### Jedna forma, segmenti (korisnik 2026-12-02, smjer; nista jos nije izvedeno)

Reorganizacija cijele aplikacije. Gdje se ovo ne slaze s ranijim tekstom ovog odjeljka (Forma Script,
Story i S-Story kao zasebne forme, slanje iz Scripta u S-Story i Story), vrijedi ovo, ali tek kad je
izvedeno; dok nije, forme rade kako su opisane.

- Aplikacija je jedan prozor koji mijenja izgled, graden na filozofiji segmenata iz Storyja. Prilog je
  niz segmenata: svaki OFF je segment, svaka izjava je segment (i najava i odjava). Novinar prilog slaze
  kao danas u Scriptu: pise OFF-ove i dodaje izjave.
- Segment je jedan zapis. Scenarij i prica su isto: tekst, ton i slika su prikazi istog segmenta, pa se
  izmjena u jednom odmah vidi u drugom. Slanja u S-Story i Story nema.
- Zatvoren segment je linija visine jednog retka teksta (vrsta, trajanje, pocetak teksta, kod izjave tko
  govori). Linije svih segmenata su uvijek vidljive.
- Otvoren je najvise jedan segment: klik na liniju ga otvara (expand) i on dobiva sav prostor izmedu
  linija; klik na drugu liniju zatvara otvoreni i otvara kliknuti; klik na liniju otvorenog ili Esc
  zatvara. Otvoreni segment lista se unutar sebe, linije ne odlaze s ekrana.
- Otvoreni segment ima mjesta za sve sto mu pripada: zoom (IN, player, OUT), tekst, prijepis, ton,
  timeline. Segment ima vise vremenskih crta na istoj vremenskoj osi, jednu ispod druge, kao Pro Tools.
- Crte segmenta (korisnik 2026-12-02): Tekst (rijeci prijepisa izjave na vremenu, tekst OFF-a poravnat
  sa snimkom), V1 slika, V2 pokrivalice, A1 govor, A2 ton, Glazba, Grafika (potpis, CG, ulaz-izlaz),
  Titl. Razina tona nije dio crte tona nego vlastita crta (po jedna za svaku crtu tona). Crta koja
  segmentu ne treba sklopi se u tanku liniju.
- Crta je kocka: nova crta (i ona koje danas nema) dodaje se kao nova kocka i redak ugovora, bez izmjene
  prozora ni drugih crta.
- Predlozak projekta iz Postavki ostaje okosnica: on kaze koje crte ima koja vrsta segmenta i nosi
  postavke montaze, i one koje ce se tek dodati. Sto je iz predloska uzeto pri nastanku segmenta,
  zapisano je u bazi projekta (pravilo Postavke montaze).
- Korisnik opcije koje mu trebaju postavlja trajno u svom predlosku (korisnik 2026-12-02): koje crte
  vidi, koje su sklopljene i ostale izbore prozora ne namjesta svaki put iznova, nego ih spremi u
  vlastiti predlozak, napravljen na osnovi zakljucanog.
- Nova mogucnost je nova crta, novi prikaz ili nova radnja segmenta, ne nova forma.
- Izvorni materijal (pool, prijepisi, izrada izjava) nije segment: dio je istog prozora iz kojeg izjava
  ulazi u prilog kao nova linija.
- Sve ostaje u Rustu. Forme su samo prikaz i daljinski upravljac; sav kod je u radnicima i procesnim
  skriptama (pravilo od 2026-12-01).

### Zajednicki rad na prilogu (korisnik 2026-12-04, smjer; nista jos nije izvedeno)

- Na istom prilogu istodobno rade novinar i montazer, svaki na svom racunalu. Sto jedan zapise, drugi
  odmah vidi, u svakoj formi.
- Racunala citaju zajednicku bazu kartica (ingest baze kamera) i zajednicku bazu projekta, uvijek kroz
  posrednika baze (`qnc-db-broker`, i preko LAN-a), kao sto vec rade QNC i QNC-AI; nijedno racunalo nema
  svoju kopiju priloga.
- Forma nije vezana uz ulogu: svaki korisnik smije u svaku formu (korisnik 2026-12-04: "Montazer moze
  voditi i snimanje OFF-a, ako novinar cita s papira"). Tko je u segmentu, odreduje korisnik koji je
  prijavljen na racunalu, ne forma.
- Cilj (korisnik: "montaza priloga traje vremenski samo malo dulje od vremena koliko je potrebno
  novinaru da napise prilog"): cim novinar napusti izjavu, montazer je moze sredivati; cim novinar
  napise OFF, montazer trazi kadrove za ono sto je novinar istaknuo.
- Svaki korisnik ima svoj otvoreni segment. Prelazak izmedu formi (Skript, Snimanje, Edit, Pregled)
  ostaje na segmentu tog korisnika; tudi otvoreni segment nikad ne pomice moj prikaz.
- Segment u kojem je netko drugi vidi se kod svih (oznaka i boja tog korisnika). Ureduje ga onaj tko je
  u njemu; drugi ga gleda i preuzima ga cim ga ovaj napusti.
- Povijest (Undo, Redo, povijest projekta) vodi se kao git: svaki korak ima autora i vrijeme, a u
  prikazu povijesti izmjene su obojene bojom autora (dnevnik projekta vec biljezi autora).

### Demo projekt (korisnik 2026-12-04, smjer; nista jos nije izvedeno)

- Uz aplikaciju se isporucuje demo projekt: prilog koji objasnjava kako se radi s aplikacijom
  (scenarij `docs/demo-prilog.md`). Korisnik ga otvara na pocetku, da se upozna s radom.
- U formama nema pomagala za ucenje ni vracanja primjera (korisnik 2026-12-04: "Vrati primjer i Tipke...
  to je nepotrebno u aplikaciji"). Tipke su u pomoci (F1) i u opisu svakog gumba.
- Demo je zaseban projekt: rad u njemu ne dira nijedan drugi projekt. Otvara se kao nova kopija
  isporucenog; isporuceni demo se ne mijenja, pa je uvijek dostupan svjez.
- Demo prolazi cijeli tijek rada: Skript (izjave, OFF-ovi s markerima i pokrivalicama, najava, odjava,
  slanje uredniku, odobrenje), Snimanje OFF-a, Edit; Pregled kao pomoc "da vidim kako izgleda".
- Demo je podatak, ne kod: nova mogucnost aplikacije dobiva u njemu segment ili zadatak, bez izmjene
  programa.

## 4. Kocke QNC-a preuzete u QNC-AI

Sve: 2026-11-12 kopiran je cijeli QNC (oznaka v-2026-11-11), 2026-11-24 i 254 kocke iz QNC-shared
(stanje 97f1704) u `crates/`. Od tada su to kocke QNC-AI-ja i mijenjaju se samo ovdje; pojedinosti u
odjeljku 5 pod tim datumima.

## 5. Zapis

Izvedeno 2026-11-11 (W0, kostur): Cargo workspace s kockama QNC-a na oznaci `v-2026-11-11`
(git, `.cargo/config.toml` dohvat kroz git ovog racunala). Kocke: `qnc-wizard-text` (rjecnik
wizarda en/hr, jezik racunala iz QNC-ove postavke `ui-language.json`), `qnc-wizard-steps` (10
koraka iz `contracts/wizard-steps.json`, jedno pravilo napredovanja: korak se otvara kad su svi
prije njega gotovi, Dalje trazi gotov prikazani korak, Natrag uvijek), `qnc-wizard-db` (modul
tablica QNC-ova posrednika baze projekta, tablica `wizard_steps`, citanje u pozadini svake 2 s,
pisanje kroz serijskog pisca), `qnc-wizard-application` (aktivni projekt kroz QNC-ov port, bez
crtanja), `qnc-wizard-board` (crtanje: koraci lijevo, prikazani korak, Natrag/Dalje; boje QNC
ljuske iz `contracts/wizard.layout.json`), program `qnc-wizard`. Koraci jos nemaju sadrzaj:
"Oznaci kao gotovo" zamjenjuje uvjet koraka dok se korak ne napravi (W2-W6).

Izmjena 2026-11-11 (korisnik: "wizard bi trebao voditi korisnika, a ne da korisnik bira sto ce
raditi"; "racunalo za montazu treba imati pokrenut daemon u trayu; kad korisnik ubaci karticu, ako
je ima u popisu, pokrece import wizard"): plan prepisan (`docs/01-wizard-plan.md`), izbornik koraka
iz W0 izbacen: koraci su samo traka napretka na koju se ne klika, prvi korak je "Kartica i kadrovi"
(11 koraka). Izvedeno W1: kocka `qnc-tray` (ikona u trayu, izbornik, obavijest, jedan primjerak
programa; Windows adapter kroz windows-sys, drugi sustavi kazu da trayja jos nema), kocka
`qnc-card-watch` (novi disk od zadnjeg pogleda, disk spojen prije prvog pogleda ne pokrece nista;
kartica po QNC-ovom katalogu kamera iz `data/ingest-transport.json`, samo citanje), program
`qnc-ai-tray` (svake 2 s pogled na diskove; kartica poznate kamere: obavijest i `qnc-wizard --card
<disk> --camera <kamera>`; nepoznat disk samo obavijest; nečitljiv disk se pokusava 5 puta), wizard s
`--card` pokazuje karticu i ne cita projekt. Provjereno: testovi (11), lazna Sony kartica u
privremenoj mapi prepoznata stvarnim katalogom, uzivo `subst X:` na laznu karticu i stvarna kartica
D: (FX6) pokrenule su wizard sa svojim diskom. Otvoreno: druga kartica dok je wizard otvoren otvara
drugi wizard (pitanje "dodaj u prilog / novi prilog" je W3); ikona je zadana ikona Windowsa;
automatsko pokretanje s prijavom (W8, uz dozvolu).

Izmjena 2026-11-11 (korisnik: "ne zelim formu vizarda, vizard moze biti sastavni dio traya tako da
nije vidljiv cijelo vrijeme i da ne treba svoju formu"; "klik na tray moze pokazati tray izbornik"):
wizard nema prozor. Uklonjeni program `qnc-wizard`, kocke `qnc-wizard-board` i
`qnc-wizard-application` i ugovor `contracts/wizard.layout.json`. Nova kocka `qnc-wizard-flow` (na
kojem je koraku prica: kartica bez projekta je korak 1, s projektom koraci iz baze projekta; bez
crtanja). `qnc-ai-tray` je wizard: kartica pokrece pricu (obavijest s iducim korakom), izbornik ikone
(klik bilo kojom tipkom) pokazuje gdje je prica (siv redak), "Nastavi: <korak>" (otvorit ce formu
koraka; do W2 samo obavijest) i Izlaz; opis ikone isto. `qnc-tray`: `set_menu`, siva stavka, lijevi
klik otvara izbornik. Provjereno: testovi; uzivo tray na izoliranoj kopiji prepoznaje `subst X:` i
karticu D: bez otvaranja prozora (log). Opazeno: citac FX6 kartice postane citljiv oko 9 s nakon
pokretanja traya, pa ga tray vidi kao tek ubacenu karticu.

Izmjena 2026-11-11 (korisnik je ubacio dvije kartice, izbornik je pokazao samo zadnju): prica drzi sve
ubacene kartice dok nema projekt, izvadena kartica izlazi iz price (`qnc-card-watch` javlja i izvadene
diskove, `Found::Gone`).

Izvedeno 2026-11-11 (korisnik: "treba dodati sigurno izbacivanje kartice"): kocka `qnc-card-eject`
(disk zakljucan, odspojen, uklanjanje dopusteno, medij izbacen, kao "Eject" sustava; disk koji nesto
drzi otvorenim se odbija kao "u upotrebi", nikad na silu; samo korijen diska; Windows adapter).
Izbornik traya ima "Izbaci: <kartica>" za svaku karticu price; izbacivanje u svojoj niti, ishod kao
obavijest. Test samo odbijanje mape koja nije korijen diska (proba uzivo: korisnik sa stvarnom karticom).

Izvedeno 2026-11-11 (korisnik: "info error prozor: vratite karticu (naziv kartice), koristi se"; "to se
mora automatski otvoriti, ili je bolje da se na sredini ekrana pojavi error info overlay"): kartica
price izvadena bez izbacivanja ostaje u prici kao izvadena (`qnc-wizard-flow` `card_out`; kartica je
odredena serijskim brojem diska, pa vracena na drugo slovo je ista) i odmah se otvara prozor greske u
sredini ekrana, iznad svega: "Vratite karticu <naziv> (D:\): koristi se" (`qnc-tray` `alert`,
sistemski prozor poruke). Vracena kartica: obavijest. Izbacena preko izbornika izlazi iz price bez
greske; odbijeno izbacivanje ("u upotrebi") je takoder prozor greske. Naziv kartice je oznaka diska i
slovo.

Popravak 2026-11-11 (korisnik: "ne otvara se na sredini ekrana nego minimizirana"): sistemski prozor
poruke iz programa u trayu Windows ne smije dovesti naprijed. Zamijenjen vlastitim overlayem greske
(`qnc-tray` `alert.rs`): prozor u sredini ekrana, iznad svih prozora, prikazan bez aktiviranja (zato se
pokaze odmah), u bojama QNC ljuske s crvenom trakom i tipkom "U redu". Provjereno snimkom zaslona
(primjer `qnc-tray/examples/alert.rs`).

Popravak 2026-11-11 (korisnik: "kartica se sama ne zatvara kad sam vratio karticu"): prozor greske ima
kljuc (`qnc-tray` `alert(key, ...)`, `close_alert(key)`; isti kljuc zamijeni stari prozor); "vratite
karticu" ima kljuc serijskog broja kartice i zatvara se sam kad je ta kartica opet unutra. Provjereno
primjerom: prozor nestane cim stigne `close_alert`.

Izvedeno 2026-11-11 (W2, prvi dio; korisnik: "B, kreni s W2"): pregled kartice prije projekta u
privremenoj radnoj bazi. Kocka `qnc-card-workspace`: privremeni QNC korijen u privremenoj mapi
sustava (`%TEMP%\QNC-AI\work-*`) s kopijama ugovora i kataloga QNC korijena, njegovim postavkama
racunala (`ingest-transport.json`, jezik, dijagnostika) i jednim pomocnim projektom koji napravi
QNC-ova Project kocka (`qnc-project-store`); brise ga ista kocka (`delete_project` skida zastitu od
brisanja), pa mapu; ostaci zaustavljenog traya brisu se na pokretanju. Kocka `qnc-card-preview`:
korak kartice price, radna baza u pozadini i QNC-ov Ingest kao zaseban program u njoj (`QNC_ROOT` =
radna baza; programi QNC-a iz `QNC_PROGRAMS`, inace mapa traya); kad prica nema kartica i Ingest je
zatvoren, radna baza se brise. Tray otvara Ingest na novu karticu i na "Nastavi". Stvarni projekt se
ne dira. Provjereno: test radne baze (napravljena s aktivnim pomocnim projektom za 0,9 s, obrisana s
projektom). Nije izvedeno: Ingest se sam ne postavlja na karticu (korisnik bira karticu u
pregledniku), oznaceni kadrovi jos ne idu dalje (W3).

Izvedeno 2026-11-11 (W2, drugi dio; korisnik: "bljeska kao da se nesto pokrece, ali nista se ne otvori;
nastavi s automatskim odabirom kartice u Ingestu"): uzrok: QNC-ov `qnc-ingest.exe` u `target/release`
je stara gradnja bez hrvatskog rjecnika i rusi se na postavci jezika `hr`. Novi program `qnc-ai-ingest`:
QNC-ov Ingest iz istih kocki kao QNC-ov (aplikacija, raspored, ploca, form host; oznaka `v-2026-11-11`)
plus kocka `qnc-card-autoselect` koja kroz Ingestove radnje (diskovi racunala, disk kartice po
serijskom broju, Odaberi) sama ide na kartice price redom, kad Ingest zavrsi prethodnu. Tray mu
predaje serijske brojeve kartica (`--card`). Za razvoj `qnc-ai-ingest.exe` se kopira uz QNC-ove
programe (`QNC/target/release`), jer odande pokrece player i pomocne programe; paket u W8.

Popravak 2026-11-11 (korisnik: "bljeskao je 5-6 puta i onda se otvorio; dodavanje druge kartice nije
registrirao"): (1) QNC-ovi pomocni programi (radnik, dekoderi, player) su konzolni i svaki je otvarao
svoj prozor konzole; tray sada pokrece Ingest sa skrivenom konzolom (`CREATE_NO_WINDOW`) koju oni
dijele. (2) Kartice price idu kroz bazu: `qnc-wizard-db` tablica `wizard_cards` (`SetCards`,
`ReadCards`, `project_target(root)`), tray ih upisuje u pomocni projekt radne baze cim se promijene
(`qnc-card-preview` `set_cards`), `qnc-ai-ingest` ih cita svake sekunde i ide i na karticu ubacenu
kasnije (`qnc-card-autoselect` `want`, svaka kartica jednom). Argumenti `--card` vise nisu potrebni.

Izmjena 2026-11-11 (korisnik: "mislim da treba pojednostaviti"; "iingest ima svoju stalnu bazu, svi
drugi citaju iz nje"; "baza je u QNC-AI"; "nemaju nikakve veze QNC i QNC-AI"; "moze biti i privremeni
json dok se ne kreira projekt"; "QNC-AI je samostalan, on samo kopira kod kocki koje postoje za
samostalni rad"): zamjenjuje tri prethodna zapisa (radna baza, `qnc-ai-ingest`, kartice kroz bazu).
Uklonjeni: `qnc-card-workspace`, `qnc-card-preview`, `qnc-ingest-launch`, `qnc-card-autoselect`,
`apps/qnc-ai-ingest` i tablica kartica u `qnc-wizard-db` (git povijest ih cuva). QNC-AI nema git
ovisnost na QNC: 35 kocki QNC-a kopirano je u `crates/` s oznake `v-2026-11-11` (one koje citanje
kartice treba i njihove ovisnosti: `qnc-scanner`, `qnc-ingest-cameras`, `qnc-camera-*`,
`qnc-sony-metadata`, `qnc-source-*`, `qnc-media-metadata`, `qnc-ui-text`, `qnc-dev-diagnostics`,
`qnc-db-broker`, `qnc-active-project-read`, `qnc-work-settings` i ostale koje one povlace;
`cargo tree` ih pokazuje). Uz njih kopirani su katalog kamera (`catalogs/camera-patterns`, revizija
2026.10.22.1), profili kamera (`catalogs/cameras`), katalog formata zapisa i rjecnici QNC kocki
(`contracts/text`); wizardov rjecnik je presao u `contracts/wizard-text`. Korijen u radu je mapa
QNC-AI-a (`data/ingest-transport.json` ovog racunala imenuje katalog kamera; `data/` nije u gitu).
Nova kocka `qnc-card-read`: kartica s popisa cita se samo za citanje (indeks kamere i zapisi svakog
klipa kroz kopirane kocke kamera, bez probea) u privremeni JSON `data/cards/<serijski>.json` (klip:
naziv, original, proxyji, slicica kamere, trajanje; upozorenja). Tray je pokrece u pozadini cim
prepozna karticu i javlja koliko je klipova procitano. Forma uvoza koja pokazuje te klipove sljedeci
je korak. Provjereno: gradnja bez ijedne veze na QNC (`cargo tree`), testovi wizardovih kocki,
`qnc-card-read` (zapis i citanje JSON-a). Na stvarnoj kartici nije provjereno (nije bila spojena).

Izvedeno 2026-11-11 (korisnik: "ne pokrece ingest"): forma uvoza QNC-AI-a. Kocka `qnc-card-pick`
(bez sucelja): klipovi svih procitanih kartica iz njihovih privremenih JSON-a (cita ih ponovno svake
sekunde), posteri sa slicica kamere (kartica samo citana, u pozadini) i oznaceni kadrovi (oznaka
zivi dok program radi; projekt ih dobiva u W3). Program `qnc-ai-ingest` samo crta: traka (kartice,
klipovi, oznaceno, Oznaci sve, Odznaci sve, "Dalje: novi prilog" jos iskljuceno) i mreza kartica
kopiranom kockom `qnc-media-card`; klik na karticu je oznaka. Mjere iz
`contracts/ui/card-pick.layout.json`, boje iz `contracts/ui/shell.layout.json`; jedan primjerak.
Kopirane jos kocke QNC-a: `qnc-media-card`, `qnc-clip-row`, `qnc-media-thumbnail`, `qnc-ui-kit`,
`qnc-key-list`, `qnc-pool-pointer`, `qnc-desktop-theme`, `qnc-board`. Tray otvara formu cim procita
karticu i na "Nastavi" u koraku kartice. `qnc-card-watch`: prvi pogled uzima sve spojene diskove kao
nove (kartica koja je unutra kad se tray pokrene pokrece pricu); disk koji nije kartica tada se samo
zapise. Provjereno uzivo: tray pokrenut s karticama D: (FX6) i G: (FX3A) procitao je 30 i 26 klipova
i otvorio formu; drugo otvaranje nije pokrenulo drugi primjerak.

Izmjena 2026-11-11 (korisnik: "zasto nisi koristio modificirani Ingest koji ima source timeline i
monitor... ne trazim da pises ponovo nego da prilagodimo"; "sto ako su kadrovi na internom disku ili
na mrezi"; "na nivou aplikacije imamo globalni direktorij u kojem se kreiraju ingest baze kao
samostalne jedinice; kada korisnik kreira svoj projekt taj projekt uzima tu bazu za svoju ingest
bazu"): zamjenjuje prethodni zapis (forma `qnc-ai-ingest`, `qnc-card-pick`, `qnc-card-read`,
privremeni JSON; uklonjeni). QNC-ov Ingest kopiran je cijeli: program `apps/qnc-ingest`, kocke
Ingesta, playera, monitora, source timelinea, preglednika (Racunalo/LAN/Intranet), pozadinskog
radnika i njihove ovisnosti (ukupno 218 kocki u `crates/`), programi `tools/qnc-player-runner`,
`tools/qnc-ingest-worker`, `tools/qnc-decoder-ffmpeg`, `tools/qnc-program-output-host`, te
`contracts/`, `catalogs/` i `seed/` QNC-a s oznake `v-2026-11-11`. FFmpeg (LGPL, build
`n8.1.3-17-gc389840894-20261011`) uz programe iz arhive na ovom racunalu
(`C:\Users\miron\tools\qnc-ffmpeg-archive`), ne iz QNC-a. Nova kocka `qnc-ingest-base`: Ingest baze
aplikacije u `data/ingest`, svaka samostalna jedinica koju napravi kopirana Project kocka
(`qnc-project-store`): vlastita mapa i baza s radnim postavkama izabranog templatea, aktivna dok
Ingest radi u njoj; trenutna je aktivna Ingest baza, inace se napravi nova. Tray je postavi pa
pokrene Ingest (skrivena konzola za pomocne programe, jedan primjerak koji je tray pokrenuo).
Provjereno uzivo: tray s karticama D: i G: napravio je Ingest bazu i otvorio Ingest nad njom. Nije
izvedeno: Ingest se sam ne postavlja na karticu; projekt price jos ne zapisuje svoju Ingest bazu (W3);
izrada baze traje oko 4 s na niti traya.

Izvedeno 2026-11-11 (korisnik: "ingest cim se ucita skenira karticu, ne ceka korisnika; ako se ubaci
nova kartica i ona se skenira"): kopirani Ingest (`qnc-ingest-desktop` `IngestApp`) sam ide na svaku
spojenu karticu poznate kamere. Nova kocka `qnc-attached-cards` (u pozadini svake 2 s: spojeni
diskovi koji su kartice po katalogu kamera, samo citanje); vracena kocka `qnc-card-autoselect`
(kroz Ingestove radnje: diskovi racunala, disk kartice, Odaberi; sljedeca kartica kad Select
prethodne zavrsi; svaka kartica jednom). Bljeskanje: kopirana Project kocka pokrece `icacls` i
`attrib` bez prozora konzole, mapa Ingest baza zakljucava se jednom. Provjereno uzivo: s karticom
G: (FX3A) Ingest se otvorio, sam otvorio disk kartice i pokrenuo Odaberi; Ingest baza je dobila
zapise, pozadinski radnik je radio.

Izmjena 2026-11-11 (korisnik: "u ingestu se cijelo vrijeme provlaci greska, koristimo windows
oznacavanje diskova, a aplikacija mora biti multi OS neutralna"; "globalni direktorij ingest baza
dodati kao direktni izbornik"; "u ingest bazu dodati naziv projekta, to ce dopisati projekt forma"):
(1) `qnc-source-bindings` `volume_label`: spojeni disk se imenuje svojom oznakom (volume label),
bez nje "Disk <serijski>" (rjecnik `source.volume_unnamed`), nikad slovom; i registrirani izvor
dobiva taj naziv kad je spojen. Put mape u pregledniku vec koristi naziv izvora. (2) Izbornik Baze
uz Racunalo/LAN/Intranet (`SourceKind::Bases`, radnja `ingest_source_kind_bases`, Alt+4 u QNC
presetu, ugovor rasporeda `kinds`, `empty_bases`, fokus): popis Ingest baza iz `data/ingest` (aktivna
s oznakom, uz svaku projekt koji ju je uzeo ili "bez projekta"); klik ili Odaberi je otvara kao bazu
u kojoj Ingest radi (`qnc-ingest-base` `BaseBrowse`: popis i otvaranje izvan niti sucelja; Ingest
zatim ucita bazu kao projekt). (3) Ingest baza ima tablicu `ingest_base_project` (jedan red: naziv
projekta, vrijeme); `qnc_ingest_base::set_project_name` je zove Project forma kad projekt uzme bazu
(W3). Provjereno: testovi `qnc-source-bindings`, `qnc-ingest-base`, `qnc-ingest-application`,
`qnc-keyboard-shortcut`, `qnc-ingest --check-contracts`. Uzivo nije provjereno.

Izvedeno 2026-11-11 (W3, prvi dio; korisnik: "nakon Selektiraj sve kada klikne UVEZI mora se otvoriti
overlay obrazac za kreiranje projekta; kad se kreira projekt naziv projekta se dodaje u ingest
bazu"): nova kocka `qnc-story-start` (bez sucelja): Uvezi u Ingest bazi bez projekta otvara obrazac
novog projekta (kopirani QNC obrazac priloga: `qnc-newsroom-sheet`, `qnc-newsroom-sheet-model`,
`qnc-settings-form`, `qnc-field-spec`); Kreiraj u pozadini napravi projekt price
(`qnc-ingest-base` `take_for_story`: kopirana Project kocka, mapa `projects/`, ne `data/ingest`;
projekt u svojoj bazi zapise koju je Ingest bazu uzeo, tablica `story_ingest_base`; baza dobije
naziv projekta; Ingest ostaje u bazi), pa uvoz krene; Odustani ne uvozi nista. Baza koja vec ima
projekt uvozi odmah; projekt koji nije Ingest baza (`active_is_base`, brzo citanje registra) uvozi
kao prije. Dok je obrazac otvoren, tipke idu obrascu, ne Ingestu. Radnje `story_sheet_confirm`,
`story_sheet_cancel`. Naziv price ne smije pocinjati s "Ingest". Provjereno: testovi
`qnc-ingest-base` (projekt price uzima bazu, baza ostaje aktivna i zna naziv),
`qnc-ingest-application`. Uzivo nije provjereno. Nije izvedeno: vrijednosti obrasca jos se ne
spremaju u bazu projekta (samo naziv).

Dopuna 2026-11-11 (korisnik: "QNC-ov NEW PROJEKT otvara, ali u njega treba dodati drop down izbornik
templatea"; "templatei se citaju iz baze"): obrazac novog projekta (kopirani `qnc-newsroom-sheet`,
`qnc-newsroom-sheet-model`) ima zadnji red Template: padajuci izbornik templatea iz registra
QNC-AI-a (`qnc-ingest-base` `templates`: `list_project_templates`, izabran je onaj koji baza drzi
izabranim), strelice ga mijenjaju kao red Obrazac; projekt price se kreira s izabranim
templateom (`take_for_story(.., template_id)`). Pokusaj otvaranja cijele Project aplikacije na
Uvezi napusten na zahtjev korisnika (nije commitan).

Izvedeno 2026-11-11 (korisnik: "iz QNC project izdvoji Postavke kao samostalni obrazac, u trayu dodaj
link Postavke; to se veoma rijetko koristi zato treba biti odvojen od wizarda"; "nedostaju ti dropdown
izbornici"): (1) Kopirana QNC Project forma (`qnc-project-desktop`, `qnc-project-blocks`,
`qnc-project-session`, `qnc-project-application`, `qnc-project-jobs` i njihove kocke) ima nacin samo
postavke (`ProjectApp::settings_only`, `qnc_project_blocks::show_settings`: desna strana preko
cijelog prozora, bez popisa projekata i bez Novi projekt, Advanced otvoren). Novi program
`qnc-ai-settings` (jedan primjerak) je otvara u korijenu QNC-AI-a; tray ima stavku Postavke. (2)
Obrazac priloga bez padajucih izbornika: QNC-AI nije imao izabran obrazac pa se otvarao prvi po
abecedi (agencija/online, bez polja s izborom); postavka racunala `data/story-sheet.json` sada bira
`commercial` kao QNC. Provjereno: Postavke se otvaraju (prozor "QNC AI: Postavke").

Izvedeno 2026-11-11 (korisnik: "u postavke treba dodati lokaciju globalnih baza, a projektna baza ide u
projektni direktorij kao i u QNC"; "lokacija ingest baza nije ista kao i lokacija projekta"): Postavke
imaju trece polje lokacije "Ingest baze (globalne)" s istim preglednikom kao lokacija projekata i
mapa exporta (`ProjectBrowserTarget::BasesRoot`, radnje `project_pick_bases_root` i
`project_bases_root_browser_*`; otvoren je samo jedan preglednik). Izbor se pamti kao postavka
racunala `data/ingest-bases.json` (`qnc-ingest-base` `folder`, `set_folder`; bez nje `data/ingest`).
Ingest baza se kreira u toj mapi, a lokacija projekata iz Postavki se vrati kakva je bila; projekt
price se kreira u lokaciji projekata iz Postavki (njegova baza u mapi projekta, kao u QNC-u), vise
ne u `projects/` koju je wizard sam postavljao. Lokacija projekata koju je prijasnja verzija
ostavila na mapi baza vraca se na `projects` (`keep_projects_apart`, i pri otvaranju Postavki).
Test: baza u mapi baza, baza price u mapi projekata, lokacija projekata nepromijenjena, druga mapa
baza. Napomena: jedna izmjena komentara u `qnc-ingest-base` napravljena je `sed`-om umjesto Edit
alatom (pravilo: samo Edit).

Pravilo 2026-11-11 (korisnik: "kod mora biti odvojen od GUI kako bi se GUI mogao naknadno mijenjati
preko GUI tools"): sve sto radi je u kockama bez sucelja (bez egui/eframe); forma samo crta prikaz
koji joj kocka da i salje radnje natrag. Kocka koja crta ne cita bazu, karticu ni datoteke.

Izvedeno 2026-11-12 (korisnik: "obriši staru bazu"; "pogledaj možeš li diskove razlikovati još po čemu,
jer glupo je dvaput pisati isti broj"): (1) `qnc-ingest-base` `forget(root, id)` brise Ingest bazu s mapom
(kopirano Project spremiste skida zastitu), nikad projekt price; primjer `examples/forget_base.rs`. Stara
baza "Ingest 2026-11-11 21:21:08 UTC" obrisana (Ingest je prije toga zaustavljen; sljedeca kartica
pravi novu bazu). (2) `qnc-source-volumes` `describe(root)`: vrsta diska (kartica/USB, disk, mrezni,
opticki) i velicina, samo citanje. Disk bez oznake zove se po vrsti ("Kartica / USB", "Disk") umjesto
"Disk <serijski>" (`qnc-source-bindings` `volume_label`, `kind_label`); serijski je u svom stupcu, a
treci stupac preglednika je velicina kao na naljepnici (decimalni GB, `size_label`; `qnc-ingest-select`
`browser`), ne ponovljena oznaka. Rjecnik `source.kind_*` umjesto `source.volume_unnamed`. Testovi
`qnc-source-volumes`, `qnc-source-bindings`, `qnc-ingest-select`. Uzivo nije provjereno.

Izvedeno 2026-11-12 (korisnik: "nazovi karticu po kameri"; "to može biti dodatni podatak"): uz velicinu
diska preglednik pokazuje kameru kartice ("Sony ILME-FX3A · 128 GB"); naziv i serijski ostaju.
`qnc-card-watch` `camera_of`: indeks i prvi zapis klipa kartice (samo tekst) i profili kamera
(`catalogs/cameras`, citani bez upisa u bazu) daju model; bez prepoznatog modela proizvodac rasporeda.
`qnc-attached-cards` (pozadinska nit, svake 2 s) daje karticu s kamerom, kamera se cita jednom po kartici;
`qnc-ingest-application` `set_cameras` je dopisuje u popis diskova. Izmjereno (primjer
`qnc-card-watch/examples/cameras.rs`, samo citanje): D: Sony ILME-FX6V 2,3 s, G: Sony ILME-FX3A 1,1 s.
Nalaz uz pitanje korisnika o nazivu i proizvodacu kartice: obje kartice nemaju oznaku volumena; sustav za
D: (CFexpress u USB citacu) daje proizvodaca i model kartice "DAJINGYU CX256GCFA", a za G: (SD) samo
citac "Generic- SD/MMC/MS PRO". Uzivo nije provjereno.

Izvedeno 2026-11-12 (korisnik: "kad na ingestu (ako ima selektiranih kadrova) korisnik klikne UVEZI,
ingest se zatvara, a Novi Projekt se otvara; kad se popunjena forma Novi Projekt zatvori, otvara se AI
Media Assist"): zamjenjuje obrazac preko Ingesta od 2026-11-11. Uvezi odmah upise odabir i probudi
pozadinski uvoz (radnik radi bez Ingesta); kad je odabir predan radniku, Ingest otvara program
`qnc-ai-new-project` i zatvara se. Taj program (`apps/qnc-ai-new-project`) crta QNC-ov obrazac novog
projekta (`qnc-newsroom-sheet`, s izborom templatea) u svom prozoru preko kocke `qnc-story-start`;
Kreiraj pravi projekt price koji uzima bazu i otvara AI Media Assist, Odustani zatvara prozor; baza koja
vec ima projekt (ili aktivni projekt koji nije baza) odmah otvara AI Media Assist. Pokretanje sljedeceg
programa je nova kocka `qnc-ai-open` (forma ne pokrece procese, test Ingesta). AI Media Assist kopiran iz
QNC-a (oznaka v-2026-11-11): `apps/qnc-media-assist-audio-ai` i 71 kocka koja je falila
(`qnc-editorial-*`, `qnc-panel-focus`, `qnc-script*`, `qnc-transcript*`...); `--check-contracts` prolazi.
Iz Ingesta uklonjeni obrazac, `story_sheet_*` radnje i ovisnosti `qnc-story-start`,
`qnc-newsroom-sheet(-model)`. Testovi `qnc-ingest-application` (31), `qnc-ai-open`, `qnc-story-start`.
Uzivo nije provjereno.

Popravak 2026-11-12 (korisnik: "sad je s ingesta preskočilo na AI Media assist"): aktivna baza vec je
imala projekt (napravljen ranije starim obrascem), pa je "Novi projekt" otisao ravno u AI Media Assist.
`qnc-ingest-base` `current`: baza koju je projekt preuzeo ne sluzi sljedecem Ingestu, tray pravi novu.
Test prosiren; primjer `examples/list_bases.rs` (samo citanje).

Izvedeno 2026-11-12 (korisnik: "treba onda u obrascu Novi projekt dodati Option dugme Aktivni projekt ili
novi projekt; ako projekt postoji onda korisnik može nastaviti dalje ili kreirati novi projekt"): kad je
prije postojao projekt price, prozor "Novi projekt" prvo pita (`qnc-choice-box`): "Nastavi: <projekt>",
"Novi projekt", "Odustani". Nastavi pridruzuje bazu tog Ingesta postojecem projektu i otvara AI Media
Assist; Novi projekt otvara obrazac. `qnc-ingest-base`: `last_story` (projekt koji je preuzeo najnoviju
drugu bazu), `continue_story`; projekt price pamti sve svoje baze u `story_ingest_bases` (vise redova,
umjesto jednoredne `story_ingest_base`, koja ostaje neiskoristena u starim projektima). `qnc-story-start`
`offer`, `go_on`, `new_story`. Tekstovi `new_project.*` (en, hr). Testovi `qnc-ingest-base`. Uzivo nije
provjereno.

Izmjena pristupa 2026-11-12 (korisnik: "globalna baza kao ingest na velikim ingest sustavima: korisnik
ubaci karticu, tray provjeri poznaje li karticu i odmah radi Select All i ingestira materijal po osnovnim
postavkama (link media); ingest proces koji pokrece tray je kopiranje postera, filmstrip i gruba wave";
"ingest formi je uvijek izvor globalna baza"; "info prozor Ingest proces u tijeku, kada zavrsi daje dugme
Pokreni QNC"; "obrazac Novi projekt tretiraj kao overlay prozor Ingest forme"; "projekt koristi dvije
baze: globalnu ingest bazu (vrsta media servera, izvorni podaci) i lokalnu projekt bazu (ono sto mi radimo
s tim podacima)"). Zamjenjuje zaseban prozor "Novi projekt" od istog dana (`apps/qnc-ai-new-project`
uklonjen) i Ingest koji sam skace po karticama. (1) Tray na poznatu karticu pokrece
`apps/qnc-ai-card-ingest` (jedan primjerak): kocka `qnc-card-ingest` vozi Ingest aplikaciju bez prozora
(Select svake kartice u globalnu bazu, Odaberi sve, uvoz po postavkama, `import_into_base`), radnik kopira
postere i radi filmstrip i val; prozor pokazuje "Ingest u tijeku", kamere, broj klipova, a kad radnik
stane gumb "Pokreni QNC" otvara Ingest formu. (2) Ingest forma vise ne prati kartice; cita aktivnu
globalnu bazu. Uvezi s odabranim klipovima pita pricu preko forme (panel `qnc-story-overlay`: Nastavi /
Novi projekt / Odustani, pa QNC-ov obrazac s templateom); odabrani klipovi idu u projekt
(`qnc-ingest-base` `take_clips`, tablica `story_clips` u bazi projekta, izvorni podaci ostaju u globalnoj
bazi; `story_clips`, `story_id`), zatim se otvara AI Media Assist i Ingest se zatvara. Testovi
`qnc-ingest-base`, `qnc-ingest-application` (31). Nije izvedeno: AI Media Assist jos radi nad aktivnom
globalnom bazom (svi njezini klipovi), a ne nad projektom s dvije baze; prozor Postavki (preklapanje).
Uzivo nije provjereno.

Dopuna 2026-11-12 (korisnik: "puni wave ne cekati, ujedno potreban je progres bar po funkciji koju
trenutno radi"): pozadinski ingest je gotov kad svaki klip baze ima poster, filmstrip (status ready) i
barem grubi val; puni val radnik dovrsava sam. `qnc-card-ingest` `Progress` (klipovi, posteri,
filmstripovi, valovi) cita iz baze jednom u sekundi u svojoj niti (`qnc-content-read` `clip_posters`,
`qnc-artifact-db`); "gotovo" tek nakon prvog pregleda kartica i Selecta svake. Prozor
`qnc-ai-card-ingest` ima traku napretka za Postere, Filmstrip i Val (n / ukupno). Uzivo: kartica D:
(30 klipova) Selecting pa Done, 30/30/30/30.

Brisanje 2026-11-12 (korisnik: "odabrana je pogresna putanja za globalne i lokalne baze, to je u razvojnom
direktoriju; izbrisi sve postojece kreirane globalne i lokalne baze"): sve globalne baze i projekti
obrisani (primjer `qnc-ingest-base/examples/forget_all.rs`, kroz Project spremiste koje skida zastitu).

Popravak Postavki 2026-11-12 (korisnik: "postavke nisu u funkciji"; "ne radi ni kreiranje template"):
lokacije (projekti, Ingest baze, export) su u Postavkama prve i uvijek vidljive; upisana putanja sprema
se na Enter ili izlazak iz polja (`ProjectIntent::CommitLocation`, `ProjectSession::commit_typed`).
Predlozak nije isao jer QNC-AI nije imao katalog aplikacija (`data/application-catalog.json`, trazi
aplikaciju grupe a); kopiran alat `tools/qnc-app-catalog`. AI napomene u Postavkama prelamaju se.
Snimci zaslona iz PowerShella bez DPI svijesti bili su odrezani: prozor je stao u sirinu.

Kopija cijelog QNC-a 2026-11-12 (korisnik: "mozda ti je najlakse kopirati cijeli QNC projekt u QNC-AI i na
njemu raditi prepravke"): kopirano 52 sto je falilo (shell `qnc-app`, Project, Story, S-Story, MA Script,
MA Audio, MA Video, desktop adapteri, AI programi i alati) s oznake v-2026-11-11; vec prepravljeno u
QNC-AI zadrzano; `tools/diagnostics` (Python i JS) izostavljen. Katalog aplikacija ima svih osam (Project a).

Zajednicki AI direktorij 2026-11-12 (korisnik: "za AI posebni direktorij koji mogu pozivati obje verzije
aplikacija"): modeli su u `C:\Users\Public\QNC-AI-share\models`, katalog AI-ja ih imenuje `share:models/...`
(`qnc-ai-catalog` `share_dir`, `model_path`; AI paket pod `share/`). Ista izmjena u QNC-u. AI biblioteke uz
programe (onnxruntime, sherpa-onnx, rife, vcomp) u `target/release` su tvrde veze na QNC-ove. Debug build
obrisan u oba projekta (korisnik: "ocisti nepotrebne kes i debug datoteke").
Dopuna (korisnik: "direktoriji ne smiju biti hardkodirani"): AI direktorij je postavka racunala
`data/ai-share.json` (`qnc-ai-catalog` `share_dir`, `set_share`, `chosen_share`; bez postavke greska, bez
zadane mape). Postavke imaju polje "AI direktorij (zajednicki)" (`LocationTarget::AiShare`,
`ProjectBrowserTarget::AiShare`, radnje kataloga `project_pick_ai_share` i `project_ai_share_browser_*`,
`ProjectSession::keep_computer_folder` za Ingest baze i AI direktorij). Upisano `C:\Users\Public\QNC-AI-share`.

Otvoreno (korisnik: "direktorij zajednickih kocki da ono sto je zajednicko ne bude duplicirano; jedino GUI
verzije su drugacije"; "korisniku izbor nacina rada: kroz Wizard ili klasicni nacin"; "tray bi koristila i
jedna i druga verzija"): predlozen jedan repozitorij (QNC-AI glavni, QNC arhiv) s jednim skupom kocki, dva
nacina rada i zajednickim trayem; ceka odluku.

Dopuna 2026-11-12 (isto pravilo, "direktoriji ne smiju biti hardkodirani"): mapa Ingest baza nema zadanu
vrijednost (`data/ingest` uklonjen, `BASES_DIR`): `qnc-ingest-base` `folder` vraca gresku kad nije izabrana u
Postavkama, pa tray ne radi ingest i javlja to; `keep_projects_apart` vise sam ne postavlja projekte u
`projects` korijena, nego javlja da se mapa projekata mora izabrati. Test prosiren. Ostaje: Project spremiste
(QNC-ov kod) ima svoju zadanu mapu projekata kad registar nema izbor.

Izvedeno 2026-11-12 (korisnik: "kocke su shared-zajednicke... ako neka aplikacija trazi promjenu kocke, orginalna
ostaje, a ta aplikacija u svoj direktorij ukljucuje promjenjenu kocku"; "GUI je samostalan po aplikaciji, AI je
shared"; "1, ugovori zajednicki"): zajednicke kocke QNC-a i QNC-AI-ja su u repou `C:\Users\miron\Projects\QNC-shared`
(247 kocki istih u oba repoa, ne GUI, s ugovorima i katalozima koje ugradjuju ili im testovi citaju). Ovaj repo ih
uzima kao path ovisnost (`qnc-x = { path = "../QNC-shared/crates/qnc-x" }` u korijenskom `Cargo.toml`); premjestene
kocke uklonjene iz `crates/`. Kocka koju wizard treba drukciju: kopija u `crates/` ovog repoa i ovisnost na nju,
original ostaje u QNC-shared. Conformance kopiran iz QNC-a (vidi kocke izvan korijena). Wizard i dalje krsi pravila
koja conformance provjerava (Ingest ovisi o Project spremistu i pricama, `qnc-ingest-base` i `qnc-wizard-db` pisu
bazu same, nedostaju docs/07 i docs/11), od prije. Detalj u AGENTS.md QNC-a. Provjereno: `cargo check --workspace`,
release gradnja s `libav`, testovi (pada samo `without_a_lease_and_without_its_executable_launching_says_so`, okolina).

Izvedeno 2026-11-12 (korisnik: "tray je jedan"; "u QNC ingestu dodati izbor ulaza Baza... tretira se kao kartica"):
klasicni QNC Ingest ima tab Baze s karticama baza koje je napravio ovaj tray; klik otvara karticu, Select je kupi u
QNC projekt. Mapa baza je jedna postavka racunala (`data/ingest-bases.json`), koju sada cita zajednicka kocka
`qnc-base-cards`; `qnc-ingest-base` vise nema svoju kopiju (`folder`, `set_folder` su njezini). Detalj u AGENTS.md QNC-a.
Izvedeno 2026-11-12 (korisnik: "na info prozoru za svaku radnju dodaj ikonu X što obustavlja taj proces, ako korisniku
nije potreban"; "dodaj u tray brisanje baze"): info prozor uvoza kartice ima uz svaku traku X. Obustavljene funkcije su
jedan zapis baze baze (`ingest_runtime` kljuc `stopped_work`, kroz javni pisac), nova kocka `crates/qnc-stopped-work`
(+ ugovor modula); radnik (`tools/qnc-ingest-worker`) ga cita svake sekunde: svaka funkcija ima svoju zastavicu koja je
njezin cancel (uvoz, posteri, filmstrip i val (radnici se ponovno slazu bez obustavljene vrste), AI kadrovi, sadrzaj,
opisi), obustavljena se ne pokrece; napravljeno ostaje; obustava vrijedi za tu bazu. Prozor ne ceka obustavljenu
funkciju (`Progress::complete`). Tray ima "Obrisi Ingest bazu": pitanje Da/Ne (`qnc-tray` `confirm`), zaustavi uvoz pa
obrise bazu i njezinu mapu (`qnc_ingest_base::forget`), kartica se ne dira. Uzivo nije provjereno.
Izvedeno 2026-11-12 (korisnik: "nisam obrisao bazu, traj je ponovo pokreno ingest u novom projektu... to treba
onemogućiti"; snimatelj nije obrisao karticu prije novog snimanja; "glupo je ponovo uvoziti ono što je uvezeno"):
tray prije uvoza provjerava je li kartica vec u nekoj Ingest bazi. Originali na kartici (`qnc-card-watch`
`card_originals`, samo citanje) usporeduju se s originalima baza (`qnc-content-read` `clip_originals_of_file` u
QNC-shared, jedini citac kataloga); `qnc-ingest-base` `known_card`: najnovija baza koja ima barem jedan original
kartice i sto je na kartici novo. Kartica u bazi u kojoj Ingest radi sada (koju prica nije uzela) ide kao prije.
Inace: bez novih klipova info prozor (8 s), nista se ne uvozi i baza se ne pravi; s novima pitanje Da / Ne / Odustani
(`qnc-tray` `ask`, `Answer`): Da dodaje nove u tu bazu (red uvoza uzima samo neuvezene), Ne pravi novu bazu samo s
novima (`new_with_only_new`, zapis `ingest_base_only_new` u bazi; prozor uvoza nakon "oznaci sve" odznaci klipove
koje stara baza ima, `not_taken`, i broji samo nove), Odustani ne radi nista. Stari klipovi ostaju u katalogu nove
baze neuvezeni (Select cita cijelu karticu). Test `a_card_a_base_has_is_known_and_a_base_of_its_new_clips_leaves_the_old`.
Uzivo: kartica D: prepoznata u bazi 22:55:02 (30 klipova, nema novih), nova baza nije napravljena. Pitanje s novim
klipovima nije provjereno uzivo.
Izvedeno 2026-11-12 (korisnik: "trebala bi ponuditi otvaranje postojećih projekata u vlasništvu korisnika... iz stare
QNC forme Projects preuzeti panel koji je prikazivao arhivu projekata (koji nisu obrisani)"; "u traju možemo dodati
link na zadnji projekt"): nova forma `apps/qnc-ai-projects` (exe `qnc-ai-projects`, jedan primjerak): popis projekata
iz kopirane Project forme (`qnc-project-blocks` `show_projects`, `qnc-project-desktop` `projects_only`, `take_opened`),
samo price koje je napravio korisnik ovog racunala (`qnc-ingest-base` `my_stories`: vlasnik iz zapisa porijekla, bez
Ingest baza; `qnc-project-session` `only`). Pretraga i X za brisanje kao u Projectu. Otvaranje (klik, Enter):
`qnc-ingest-base` `open_story` vraca najnoviju Ingest bazu te price kao bazu u kojoj se radi (prica bez baze postaje
aktivna sama), pa se otvara AI Media Assist kao nakon Uvezi, a forma se zatvara. Tray: stavke "Zadnji projekt: naziv"
(`last_story`, cita se svakih 10 s; otvara isto) i "Projekti"; kartica vec uvezena bez novih klipova pita "Otvoriti vase
projekte?" (Da otvara formu Projekti). Uzivo: forma se otvorila, nasla 1 projekt korisnika; otvaranje projekta i
stavke traya nisu provjerene uzivo.
Popravak 2026-11-12 (korisnik: "transkript najduže izjave napravljen je značajno lošije nego u QNC, puno nedostaje";
"kad je riječ o miši... taj tekst"): u bazi 22:03 prijepisu Mironik 3608 falilo je 1444-4266 (56 s). Red prijepisa je
dugi klip dvaput prekinuo za kraće (1463, 4268); nastavak usred klipa slusa sekundu sire (`padded`) i u tom nacinu
`qnc-transcribe-run` je retke davao tek na kraju, pa je dio koji red zapise pri ustupanju (`keep_part`) bio bez
njih, a sljedeci nastavak krenuo je iza njega. Sada se retci daju cim su cuti, odrezani na trazeni raspon
(`lines_cut`). Postavke prijepisa (CH1, hr, Parakeet, prag) iste su kao u QNC-u. Isti klip u bazi 22:55 (jedno
ustupanje) ima potpun tekst. Primjer `qnc-transcript-db/examples/line_words.rs` (samo citanje) u QNC-shared.
Prijepis u bazi 22:03 nije napravljen ponovno.
Izmjena 2026-11-12 (korisnik: "timecode broji trajanje od početka, a trebao bi davati timecode playholdera, a ne
trajanje; njega može davati kao informaciju; za izjave je bitan timecode"): traka source timelinea (zajednicka kocka
`qnc-source-dock` u QNC-shared, vrijedi i za klasicni QNC) prvo pokazuje TC playheada (timecode izvora), pa IN, OUT i
Trajanje kao do sada. Aplikacije izgradjene 2026-11-13 (desktop i Story s `libav`).
Ponovni prijepis 2026-11-13 (korisnik: "izgradi i prepiši 3608"): Mironik 3608 u bazi 22:03 prepisan je ponovno
kroz isti red prijepisa (primjer `qnc-transcribe-queue/examples/again.rs`, kopiran uz aplikaciju jer red trazi
programe uz sebe), 105 s u jednom prolazu. Tekst 1444-4266 ("kad je riječ o miši...") je tu; ostale stanke 2-3 s.
Popravak 2026-11-13 (korisnik: "u tab Prijepisi stavio si i klipove koji nemaju prijepis"): uvoz kroz tray prepise
svaki klip, a klip bez govora dobije prazan prijepis (0 redaka). Tab Prijepis uzimao je svaki klip s prijepisom.
Sada uzima samo klipove ciji prijepis ima rijeci (`qnc-transcript-db` `read_spoken`, nova operacija `ReadSpoken` u
QNC-shared; `qnc-transcript`). Radnik i dalje koristi `read_transcribed` (klip bez govora se ne prepisuje ponovno).
Test prosiren. AI Media Assist izgradjen 2026-11-13.
Izmjena 2026-11-13 (korisnik: "početni TC, položaj playholdera, završni TC i prikaz trajanja odabranog dijela klipa
(novog virtualnog SubClipa), njegovo trajanje, ne TC"; "nepotreban je prikaz IN/OUT, on je zapisan u bazi";
"povećaj prikaz nivoa tona, prekratak je, na svim formama istih dimenzija"): traka source timelinea (`qnc-source-dock`
u QNC-shared) iza naziva klipa pokazuje TC pocetka klipa, TC playheada, TC kraja klipa (i kad je izjava povecana:
`SourceTimeline::with_clip_frames`, `qnc-source-timeline-view`) i trajanje dijela IN-OUT kao trajanje
(sekunde:slike, od minute minute:sekunde:slike), bez IN/OUT; zamjenjuje "Trajanje do playheada" od 16. 10. Mjerac
razine (`qnc-level-bar`) je 200 px (prije 78 px), gumbi NORM, AI, ZADRZI isti; jedna kocka, iste mjere u svakoj formi.
Klasicni QNC dobiva istu traku (bez `with_clip_frames`: kraj je kraj prikazanog dijela).
Dopuna 2026-11-13 (korisnik: "da ne bi netko krivo shvatio duljinu odabranog dijela, prikaz broja frejmova neka bude
druge nijanse boje"): u trajanju je broj slika (iza zadnje dvotocke) u boji fokusa teme timelinea.
Izmjena 2026-11-13 (korisnik: "moraš formama zadati da se otvore jer se ne vidi dio UI"): Ingest, AI Media Assist,
MA Script, MA Audio, MA Video, S-Story i Story otvaraju se maksimizirane (`with_maximized(true)`, kao desktop i Project).
Popravak istog dana (korisnik: "i dalje se otvara djelomično"): forme su vec imale `with_maximized(true)`, ali eframe
po zadanom pamti zadnju velicinu prozora i vraca je pri otvaranju; sada `persist_window: false` kao desktop.
Popravak 2026-11-13 (korisnik: "i dalje ne prikazuje na punom ekranu"; izmjereno: AI Media Assist 1294x798 na ekranu
1536x864, `IsZoomed` false): zastavica `with_maximized` u graditelju prozora na Windowsima nije bila dovoljna. Forme
pri pokretanju salju `ViewportCommand::Maximized(true)`, a pocetna velicina 1280x760 je uklonjena. Provjereno
pokretanjem MA Video: `IsZoomed` true, prozor preko cijelog ekrana.
Rjesenje istog dana (korisnik: "najprije se otvorio manji pa maksimizirao"; "to je zakrpa, nije rješenje"): uzrok je u
winitu. eframe drzi wgpu prozor skrivenim do prvog crtanja, a winit ga prikazuje sa `SW_SHOWNOACTIVATE`, sto na
Windowsima prikaze prozor u njegovoj normalnoj velicini i tek ga onda opet maksimizira. Nova kocka
`crates/qnc-form-window`: normalna velicina prozora forme je radna povrsina ekrana (`SPI_GETWORKAREA`, procitana prije
nego winit ukljuci svijest o mjerilu ekrana, dakle u logickim tockama), uz maksimiziranje i bez pamcenja zadnje
velicine; normalni i maksimizirani prozor su isti, nista manje se ne prikazuje. Sedam formi (Ingest, AI Media Assist,
MA Script, MA Audio, MA Video, S-Story, Story) predaju joj samo naslov i aplikaciju (`qnc_form_window::run`); naredba
`Maximized` i skrivanje uklonjeni. Izmjereno (MA Video, svakih 25 ms): prozor se pojavi 1550x878 i odmah je
maksimiziran. Ostali OS: samo maksimiziranje (radna povrsina se zasad cita samo na Windowsima).
Ispravak istog dana (korisnik: "i dalje se pokaže manji prazan prozor a onda maximize"; izmjereno svim prozorima
procesa bez pauze: prikazan maksimiziran, skriven, prikazan u normalnoj velicini i prazan, skriven, prikazan):
prozor stvoren kao maksimiziran Windows odmah prikaze (`SW_MAXIMIZE`), eframe ga skriva do prvog crtanja, winit ga
ponovno prikazuje u normalnoj velicini. `qnc-form-window` vise ne stvara prozor maksimiziran: stvara ga na mjestu i u
velicini radne povrsine, eframe ga prikaze jednom, nacrtan, a dvije slike kasnije trazi se `Maximized`. Izmjereno: prozor
se pojavi jednom (1550x902), za 112 ms je maksimiziran (1550x878); bez skrivanja i bez manjeg prozora.
Dopuna istog dana (korisnik: "uskladi normalni prozor s maksimiziranim"): normalni prozor dobiva mjesto koje Windows
daje maksimiziranom: okvir tik izvan radne povrsine, unutrasnjost = radna povrsina ispod naslovne trake. Okvir i
naslovna traka citaju se pri stvarnom mjerilu ekrana (`AdjustWindowRectExForDpi`, nit privremeno svjesna mjerila;
pri 125 % okvir je 9 px, a ne 8 tocaka x 1,25) i daju u tockama. Izmjereno u fizickim pikselima: normalni i
maksimizirani prozor 1938x1098 na -9,-9, unutrasnjost 1920x1051; maksimiziranje ne mijenja nista vidljivo.
Izmjena 2026-11-13 (korisnik: "info prozor importa ostaje istih dimenzija, nije dio desktopa; dok se odvija import
korisnik moze raditi nesto drugo; ako ga minimizira, kad import zavrsi treba se otvoriti iznad drugih aplikacija"):
prozor uvoza kartice (`apps/qnc-ai-card-ingest`) kad je uvoz gotov vraca se iz minimiziranog, dolazi iznad ostalih
aplikacija (`WindowLevel::AlwaysOnTop`, `Focus`, treptanje na traci zadataka) i ostaje iznad dok korisnik u njemu ne
klikne ili tipka; tada je obican prozor.
Odluka 2026-11-13 (korisnik: "zasebni prozori ostaju za sada, naknadno ćemo odlučiti finalno rješenje"): forme
QNC-AI-ja ostaju zasebni prozori (maksimizirani); desktop (`qnc-app`, jedan prozor s launch barom) se ne uvodi dok
korisnik ne odluci. Otvoreno pitanje za tada: launch bar bi citao slijed aplikacija price kojoj baza pripada (aktivna
je baza, a njezin slijed je samo Project).
Izvedeno 2026-11-13 (korisnik: "ako nešto ima A1 i tretman Izjave... ako se kadar potpuno promijeni to treba analizirati
jer se iz toga mogu izvući pokrivalice"; "ne označavaš odzume ili zumove"): (1) Zum i odzum. `qnc-shot-detect` uz pomak
cijele slike trazi i povecanje oko sredine (`zoom_scale`: mjerila 1±k/100, bilinearno uzorkovanje, srednji dio slike, prihvaca
se samo kad je barem 15 % bolje od mjerila 1); par slika koji raste 3 %+ u sekundi je zum, koji se smanjuje odzum
(`Camera::ZoomIn`, `ZoomOut`, imena `zoom_in`, `zoom_out`); dio je niz parova iste vrste, najmanje 3 s. Baza analize,
pregled sadrzaja i opis kadra uzimaju ih kao upotrebljive dijelove; natpisi `shots.camera.zoom_in/zoom_out` (zum, odzum) u
Video AI panelu i AI pokrivalicama. Test `a_take_gives_its_zoom_in_and_its_zoom_out`. (2) Izjava s promjenom kadra. Analiza
kadrova uzima i izjave (kad je prijepis gotov); pregled sadrzaja uzima izjavu samo kad je analiza nasla barem dva kadra
(`tools/qnc-ingest-worker` `AiTakes`: `shots`, `content`; `qnc-shot-content-run` `look_missing` filtrira po `pace.takes`).
Izjava se vise ne odlucuje za cijeli klip nego po kadru (`qnc-shot-content-run` `statement_shots`): kadar koji izgleda kao
izjava i ima govor na A1 ostaje cijeli (vrsta `statement`), ostali kadrovi istog klipa daju svoje dijelove za AI pokrivalice.
Klipovi vec analizirani ne dobivaju zum dok se ne analiziraju ponovno (`ANALYSIS_VERSION` nije podignut); izjave dosad nisu
bile analizirane, pa ih radnik uzima sam. Testovi `qnc-shot-detect`, `qnc-shot-db`, `qnc-shot-content-run`,
`qnc-shot-caption-run`, release gradnja radnika. Uzivo nije provjereno; pravilo `statement_shots` nema vlastiti test.
Izmjena 2026-11-13 (korisnik: "da, podigni verziju analize"): `qnc-shot-db` `ANALYSIS_VERSION` 2 -> 3 i `qnc-shot-content-db`
`CONTENT_VERSION` 3 -> 4 (sadrzaj kadra se veze na dijelove analize, pa se radi iznova uz nju): svi klipovi aktivnog projekta
analiziraju se i pregledavaju jednom ponovno i dobivaju zum, odzum i izjavu po kadru. Opisi kadrova (Florence-2) su po kljucu
kadra u bazi racunala, pa novi kadrovi dobivaju svoje. Testovi `qnc-shot-db`, `qnc-shot-content-db`, `qnc-shot-content-run`,
release gradnja radnika, `cargo check` QNC-a. Uzivo nije provjereno.
Popravak 2026-11-13 (korisnik: "pogledaj log, imamo specificnu situaciju, dvije kartice ubacene"; log i baza 15:32:19 22f0,
samo citanje): G: (FX3A) se uvozila, a D: (FX6V) ubacena dok je prozor uvoza radio usla je u istu bazu i svih 30 klipova
dobilo je "Izvor medija nije povezan u konfiguraciji": pozadinski proces procitao je izvore jednom pri pokretanju, kad D:
nije bila spojena. D: je zatim na 3 s nestala i vratila se, a prozor uvoza je nije ponovno odabrao (pamtio ju je kao
obradenu), pa neuspjeli klipovi nisu vraceni u red. (1) `qnc-ingest-import-worker` `ConfigMediaOpener::of_root`: izvor
koji nije na popisu cita se ponovno iz korijena (diskovi spojeni sada) i trazi jos jednom; `tools/qnc-ingest-worker`
(`sources_now`): dovrsetak zapisa, posteri i analiza kadrova isto. (2) `qnc-card-autoselect` `want`: kartica koje vise
nema zaboravlja se, pa se po povratku ponovno odabire i Uvezi vraca neuspjele klipove u red (test
`a_card_taken_out_and_back_is_gone_to_again`). Primjer `qnc-content-read/examples/import_errors.rs` (QNC-shared, samo
citanje). Testovi `qnc-card-autoselect`, `qnc-card-ingest`; `qnc-ingest-import-worker` 20/22 (dva testa padaju i bez ove
izmjene). Radnik nije zamijenjen (radio je i drzao datoteku). Otvoreno: kartica koju neka baza vec ima, ubacena dok prozor
uvoza radi, ulazi u tekucu bazu bez provjere; PMW-300 (E:) dala je 0 klipova; QNC ima svoju kopiju uvoza s istom greskom.
Izmjena 2026-11-13 (korisnik: "ako je baza uvezena wizard ispise pored naziva kamere da je uvezena vec.. dodaje se samo linkovi
na prethodno uvezenu bazu, ponovo se ne uvozi"): `qnc-attached-cards` uz svaku spojenu karticu jednom trazi raniju bazu (ne
onu u kojoj Ingest sada radi) koja vec ima njezine klipove (`AttachedCard.elsewhere`; `qnc-ingest-base` `known_card_elsewhere`,
zajednicka provjera `known_among`). Prozor uvoza (`qnc-card-ingest`): tekuca baza dobiva vezu na tu bazu (`qnc-ingest-base`
`link_active_to`, tablica `ingest_base_links` u bazi, u zasebnoj niti); kartica koju ta baza ima cijelu se ne odabire,
kartica s novim klipovima odabire se, a klipovi koje povezana baza ima ne uvoze se (`not_taken` broji i povezane baze); prica
koja uzme bazu uzima i povezane (`write_story_base`). Prozor pise svaku karticu u svom retku, a poznatu uz kameru "vec uvezeno
(<baza>), dodana je veza na tu bazu" ili "... uvoze se samo nova: n" (`Status.cards`, `CardLine`; rjecnik wizarda
`card_ingest.already_imported`, `_new`). Testovi `qnc-attached-cards`, `qnc-card-ingest`, `qnc-card-autoselect`,
`qnc-wizard-text`; release gradnja radnika i prozora uvoza (tray je radio, nije zamijenjen). `qnc-ingest-base` veze nemaju test.
Uzivo nije provjereno.
Izmjena 2026-11-13 (korisnik: "ako nema baza, brisanje baze bi trebalo biti neaktivno (blijeda slova)"): stavka trayja "Obrisi
bazu" je neaktivna kad nema nijedne Ingest baze; broj baza cita se uz zadnji projekt (svakih 10 s) i odmah nakon brisanja baze
(`apps/qnc-ai-tray` `menu(.., has_bases)`); baze koje se ne mogu procitati ne gase stavku (brisanje tada kaze zasto). Tray
izgraden (release).
Izmjena 2026-11-13 (korisnik: "daj tray-u ikonu QNC"): nova kocka `crates/qnc-app-mark` (`qnc_mark(size)`: bijelo "QNC"
fontom Hack koji QNC vec nosi, na plavom zaobljenom kvadratu, RGBA bez predmnozene prozirnosti, crtano cetiri puta vece pa
smanjeno). `qnc-tray` `Tray::start(.., icon: Option<fn(u32) -> Vec<u8>>)`: Windows adapter trazi sliku u velicini male
ikone zaslona (`SM_CXSMICON`) i od nje pravi ikonu (`CreateIconIndirect`); bez slike ili kad je sustav ne uzme, opca
ikona aplikacije. Tray je predaje. Primjer `qnc-app-mark/examples/save_mark.rs` sprema PNG-ove za pregled. Test
`the_mark_has_its_size_clear_corners_and_white_letters_in_the_middle`, release gradnja trayja. Popravak: maska ikone popunjena
nulama (bitmapa bez bitova imala je sto god je bilo u memoriji); drugi primjerak trayja u log pise da prvi radi. Izmjena
(korisnik: "ikona se vidi, podebljaj slova, neka kocka bude crna"): kvadrat crn, slova podebljana sirenjem za 2,8 % kvadrata
(`thicker`). Uzivo: ikona se vidi u traci.
Izmjena 2026-11-13 (korisnik: "neka uvoz po vremenu nastanka"; izabrao to umjesto "najveci najprije"): red uvoza uzima
klipove redom kojim su snimljeni: `qnc-content-store` (QNC-shared) ClaimNext slaze po vremenu snimanja (`created_at_utc`,
iz `creation_time` zapisa kamere) kao trenutku, bez obzira na zonu koju je kamera zapisala; klip bez vremena dolazi iza, po
nazivu. Zamjenjuje "najkraci prvi" od 12. 11. Vrijedi za QNC i QNC-AI (ista kocka). Test
`the_import_takes_the_clips_in_the_order_they_were_recorded`. Uzivo nije provjereno.
Izmjena 2026-11-13 (korisnik: "u trayu otvaranje izbornika direktorija, ako izvor nije kartica nego neki direktorij"): tray
ima stavku "Uvoz iz direktorija…" (`INGEST_FOLDER`); ona otvara prozor uvoza s `--folder` u bazi koju daje
`qnc_ingest_base::current` (dok prozor uvoza vec radi, tray kaze da je uvoz u tijeku). Prozor (`qnc-ai-card-ingest`) tada
pokazuje Ingestov preglednik izvora (Racunalo / LAN / Internet / Baze, mape, Odaberi / Odustani) istom kockom kao Ingest forma
(`qnc-ingest-blocks` `source_browser`, novi javni ulaz na postojeci panel). `qnc-card-ingest` `start_folder`, `view`,
`choose`, `Phase::Choosing`: spojene kartice se ne odabiru; Odaberi direktorija je Ingestov Select tog direktorija (karta
kamere ili pojedinacne datoteke, kao u Ingestu), zatim isto kao kartica (svi klipovi, uvoz po postavkama, posteri, valovi,
filmstrip, AI). Odustani zatvara prozor (baza koju je `current` napravila ostaje prazna). Rjecnik wizarda
`tray.ingest_folder`, `tray.ingest_runs`, `card_ingest.choose_folder`. Testovi `qnc-card-ingest`, `qnc-wizard-text`, release
gradnja trayja i prozora uvoza. Uzivo nije provjereno.
Dopuna 2026-11-13 (korisnik: "dok uvozi s jedne kartice ne dozvoljava pristup direktorija uvozu"): prozor uvoza je i dalje
jedan, ali uvoz iz direktorija radi i dok on uvozi karticu: tray pokrene prozor s `--folder`, a taj primjerak, kad prvi vec
radi, da mu signal i zavrsi (`qnc-tray` `Signal`: imenovani dogadaj sesije, samo "sad", bez stanja; `listen`, `fired`, `fire`).
Prozor koji radi tada pokaze preglednik (`qnc-card-ingest` `pick_folder`); preglednik uzme tek kad nijedna kartica nije u
Selectu, a dok ga korisnik drzi kartice se ne odabiru; uvoz, posteri, valovi i AI vec odabranih klipova idu dalje u pozadini.
Odaberi direktorij dodaje njegove klipove u istu bazu; Odustani vraca na uvoz kartice (`cancel_folder`), a prozor pokrenut
samo za direktorij zatvara. Uzivo nije provjereno.
Popravak 2026-11-13 (korisnik: "kaze da je kartica vec uvezena, a ja sam obrisao bazu prije toga"; log: potvrda brisanja u
23:42:48, Izlaz iz trayja 8 s poslije, bez "base deleted"): brisanje ceka da pozadinski posao pusti bazu (do 60 s), a Izlaz je
zavrsio tray usred toga, pa je baza ostala i kartica je u sljedecem pokretanju bila poznata. Sada tray odmah javi da brise
(`tray.base_deleting`), a Izlaz dok brisanje traje kaze da ce izaci kad baza bude obrisana i izade tek tada
(`tray.quit_after_delete`, `quitting`). Uzivo nije provjereno.
Izmjena 2026-11-13 (korisnik: "ako prepoznajes kameru, dodaj i naziv kamere pored broja kartice, jer sami brojevi ne govore
puno"; log: brisanje baze 658c ovaj put zavrseno, preglednik direktorija tijekom uvoza otvoren): tray kameru kartice imenuje
po profilima kamera (`qnc_card_watch::camera_of`: model, npr. "Sony ILME-FX3A"; bez prepoznatog profila obitelj iz kataloga
kao prije); poruke (vracena, vec uvezena, izbacena, vratite karticu), stavke izbornika i status wizarda pisu karticu s
kamerom (`qnc-wizard-flow` `Card::name_with_camera`: "XAVC (G:\) · Sony ILME-FX3A"); log `card ... camera=`. Uzivo: log
pokazuje "camera=Sony ILME-FX3A" za karticu G:.
Izmjena 2026-11-13 (korisnik: "cim je zavrsen Prijepis ucini dostupnim dugme Pokreni QNC, a preostali procesi neka nastave u
pozadini"): u prozoru uvoza "Pokreni QNC" je dostupan cim su svi klipovi uvezeni i im je prvi kanal cut (prijepis gotov,
zaustavljen ili iskljucen u postavkama; `qnc-card-ingest` `Progress::ready_for_qnc`), ne tek kad je sve gotovo. Klik otvara
QNC i zatvara prozor; filmstrip, valovi i AI rade dalje u pozadinskom procesu, koji ne ovisi o prozoru. Test
`qnc_can_start_once_every_clip_is_imported_and_heard_the_rest_goes_on`, release gradnja prozora. Uzivo nije provjereno.
Izmjena 2026-11-13 (korisnik, slika preglednika u prozoru uvoza: "na ovom direktorij panelu treba takoder pisati naziv
kamere"): u popisu diskova uz disk spojene kartice pise model kamere ("Kartica / USB · Sony ILME-FX3A"). `qnc-card-ingest`
cita spojene kartice i kad je pokrenut samo za direktorij (`card_cameras`, po serijskom broju volumena; za uvoz se kartice i
dalje uzimaju samo uz uvoz kartice), `qnc-ingest-blocks` `source_browser(.., cameras)`; Ingest forma predaje prazan popis
(nema promjene). Uzivo nije provjereno.
Izmjena 2026-11-14 (korisnik: "bazi mozes umjesto teksta Ingest dati naziv kamere, i u trayu dodati podatke s koje lokacije
se uvozi (kad je odabran iz direktorija)"): nova baza se zove po kameri kartice (`qnc-ingest-base` `current_for`,
`new_with_only_new(.., what)`; ime ostaje s prefiksom "Ingest" po kojem se baze prepoznaju, a prikazuje se oznaka bez njega:
"Sony ILME-FX3A 2026-11-14 00:01:45 7c4c"); baza za direktorij "Direktorij <vrijeme>" (`tray.folder_base`). Izabrani
direktorij prozor uvoza upisuje u bazu (`add_source`, tablica `ingest_base_sources` u bazi, put kako ga pokazuje preglednik),
a tray ga cita svake 2 s (`active_sources`) i pokazuje u izborniku i opisu ikone ("Uvoz iz: E:\", `tray.source`). Testovi
`qnc-ingest-base` (ime po kameri), release gradnja trayja i prozora. Uzivo nije provjereno.
Odluka 2026-11-14 (korisnik: "razlicite kartice se trebaju uvoziti u svoje baze, ne u zajednicku bazu"; izabrao opciju 2):
svaki izvor (kartica ili direktorij) ide u svoju bazu i uvoze se istodobno: svaka baza ima svoj prozor uvoza i svoj pozadinski
proces, neovisno o aktivnom projektu.
Prosirenje pravila 2026-11-14 (korisnik odobrio: "da, odobravam, kreni"; dopunjuje pravilo 3 i 4.1 root AGENTS.md QNC-a):
proces moze dobiti projekt na kojem radi (`qnc-work-settings` `PINNED_PROJECT_ENV` = `QNC_WORK_PROJECT`, `pinned_project`,
`SettingsReader::with_project`); tada mu je to "aktivni projekt" umjesto onog u `app_settings.active_project_id`. Taj projekt
nikad nije izmisljen: bira ga program koji pokrece proces iz registra (tray QNC-AI-ja iz registra baza). Samo lokalni registar
(preko mreze jasna greska); server postavki uvijek daje aktivni projekt iz baze. Korisnik 2026-11-14: baze su kartice s
kojima QNC radi (kopirani klipovi ili linkovi na klipove na kartici, po postavkama); projekt nastaje tek u Ingest formi, gdje
korisnik odlucuje sto ide u projekt; tray samo uvozi kartice, u pozadini, da je pri montazi sve vec na raspolaganju.
Izvedeno: tray (`Windows`) drzi prozor uvoza po bazi: nova kartica dobiva novu bazu nazvanu po kameri (`qnc-ingest-base`
`new_base`, aktivni projekt ostaje kakav je bio), direktorij svoju bazu "Direktorij"; prozor se pokrece s `QNC_WORK_PROJECT`
= ta baza i `--card <serijski broj>` (prozor uvozi samo svoju karticu, `qnc-card-ingest` `only_card`; jedan prozor po bazi,
`OneCopy` po bazi; naslov prozora je oznaka baze). Kartica vracena dok njezin prozor radi pripada tom prozoru. Pozadinski
proces koji prozor probudi nasljeduje bazu. `qnc-ingest-base` "radna baza" je zadana baza procesa, inace aktivna (`working`).
Brisanje baze: tray zavrsi njezin prozor i upise u bazu da se brise (`mark_closing`, tablica `ingest_base_closing`);
prozor i pozadinski proces te baze tada zavrse (`closing`). "Pokreni QNC" ne mijenja aktivni projekt (Ingest forma baze
vidi kao kartice, tab Baze). Testovi `qnc-work-settings` (`a_reader_given_a_project_reads_it_whichever_the_database_marks_active`),
`qnc-ingest-base`, `qnc-card-ingest`, `qnc-active-project-read`, release gradnja trayja. Uzivo nije provjereno. Nije izvedeno:
`new_with_only_new` (nova baza samo s novim klipovima poznate kartice) jos cini bazu aktivnom.
Popravak 2026-11-14 (korisnik: "iako sam brisao, stare baze nisu obrisane"; log: "Obrisi bazu" uzima aktivnu bazu, pa su
baze koje nisu aktivne ostajale): izbornik trayja ima stavku "Obrisi bazu: <naziv>" za svaku Ingest bazu (`DELETE_BASE_OF`
+ redni broj), brise se izabrana; dok se jedna brise, druga ceka (`tray.delete_base_busy`). Bez baza ostaje siva stavka.
Usput iz loga: drugi prozor se zatvarao jer je radio stari program prozora (nova gradnja nije mogla zamijeniti pokrenuti),
pa je stari prozor obje kartice uzeo u istu bazu; s novim programom rade dva prozora i dva pozadinska procesa istodobno.
Popravak 2026-11-14 (korisnik: "klik na prozor tray ingesta taj prozor prebaci u front; vise prozora s pomakom"; log: prvi
gotov prozor ostao je iznad svih i skrio drugi): prozor koji je zavrsio i dosao naprijed vraca se na obicnu razinu i kad
izgubi fokus (nakon 1 s), ne samo na klik u njega. Tray prozoru daje `--place <broj otvorenih>`, prozor se otvara 36 px
dolje-desno po svakom (najvise 8 mjesta).
Izmjena 2026-11-14 (korisnik: "na tray ingest prozoru ne treba biti dugme Pokreni QNC, nego info izbornik koji kaze sta je
uvezeno, sta je jos u tijeku, s pitanjem zelite li da pokrenem QNC ili cekamo da kompletan Ingest zavrsi"): dugme uklonjeno
iz prozora uvoza. Tray svake 2 s u pozadini cita napredak svake baze koju je otvorio (`qnc-card-ingest` `progress_of`,
`qnc-ingest-base` `not_taken_of`; baza ostaje na popisu i kad je prozor zatvoren). Pravilo pitanja je kocka `StartAsk`
(testovi): jedno pitanje za sve baze kad je prva spremna za montazu (uvezena i prepisana), a druga jos radi (Da: pokreni QNC,
ostalo ide u pozadini; Ne: cekamo); ako korisnik ceka, ponovno kad je sve gotovo; nova kartica pocinje novi krug. Da otvara
`qnc-ingest` (`qnc-ai-open`). Uz pitanje: popis baza s brojem uvezenih klipova i stanjem (sve gotovo, spremno za montazu, u
tijeku). Uz to (korisnik: "kada su kartice uvezene ne treba vise javljati da su kartice potrebne"): kartica ciji su klipovi
svi uvezeni, izvadena bez izbacivanja, vise ne javlja "vratite karticu"; ponovno ubacena provjerava se ima li novih klipova
(postojeci `card_check`). Uzivo nije provjereno.
Izvedeno 2026-11-14 (korisnik: "istrazi moze li se u istom prolazu raditi AI kadrovi, filmstrip, val"; "bitno je ukupno
vrijeme cekanja"; "da, kreni s 1 i 2"): mjereno na kopijama FX6V klipova (samo citanje): citanje zvuka za val 1 GB za 1,5 s,
AI kadrovi jednog klipa 283 intra slike za 27 s (oko 95 ms po slici, dekodiranje 4:2:2 10-bit), 4 klipa istodobno 2,1x brze;
zajednicki prolaz bi ustedio samo 13 slika filmstripa po klipu, pa nije izveden. U logu uvoza 103 klipa AI kadrovi su cekali
prijepis svakog klipa i zavrsili 7,5 min iza njega, jedan klip po jedan. (1) `qnc-shot-analysis` (QNC-shared) dekodira do 4
serije od 16 slika odjednom (`MOST_DECODERS`, najvise pola niti racunala), svaka u svojoj mapi; isti klip 27 s -> 13,5-16 s,
isti kadrovi i dijelovi. (2) `tools/qnc-ingest-worker` `ai_takes`: AI kadrovi uzimaju svaki kopirani klip, ne cekaju prijepis
(pregled sadrzaja i dalje ceka, za izjave). Uzivo nije provjereno.
Izmjena 2026-11-14 (korisnik: "15 minuta cekanja za prijepis je neupotrebljivo, montaza ne moze poceti bez prijepisa";
"prijepis mora biti u priblizno vrijeme filmstripa i vala"; "SigLIP, pa tek zatim opisi; opisi nam vise sluze za treniranje
SigLIP-a"): log: prijepis (Parakeet, ispod normalnog prioriteta) radio je 2,6-3x stvarnog vremena, a sam na racunalu oko 8x,
jer su AI dekoderi slika (do 4 ffmpega, normalni prioritet), SigLIP i Florence (ispod normalnog, kao prijepis) dijelili
procesor s njim. Redoslijed prioriteta sada: player, sucelje, prijepis (ispod normalnog), a pozadinske slike najnize (idle):
dekoder slika filmstripa i AI kadrova (`qnc-ffmpeg-decode` `run_filmstrip_command` `background`, QNC-shared; slike zooma reza
ostaju normalne), SigLIP i Florence (`tools/qnc-shot-content-siglip`, `tools/qnc-shot-caption-florence`). Opisi (Florence) ne
rade vise usporedno s uvozom, nego tek na kraju rada pozadinskog procesa, poslije SigLIP-a. Uzivo nije provjereno.
Popravak 2026-11-14 (korisnik: "ne da brisati bazu ni izbaciti karticu ni iskljuciti tray"; log: pozadinski proces radio je
opise za bazu u brisanju): nit koja prati bazu (zatvorena, drugi najam, baza se brise) radila je samo dok traje uvoz, pa zadnji
AI krug poslije uvoza nitko nije zaustavio; brisanje je cekalo bazu, a Izlaz traya brisanje. `tools/qnc-ingest-worker` prati
bazu cijeli rad (`watching`). Tray napredak baza cita svake 10 s (svake 2 s trosio je oko cetvrtine jezgre).
Dopuna 2026-11-14 (korisnik: "aktivirati sistemsko izbacivanje kartice kada korisnik iz traya iskljucuje karticu"; log: citac
je karticu nakon izbacivanja medija odmah ponovno spojio): `qnc-card-eject` poslije zakljucavanja, odmontiranja i izbacivanja
medija pusti disk i zatrazi od sustava uklanjanje uredaja diska, a kad ga sustav ne pusti, uredaja na kojem visi (citac), kao
"Sigurno ukloni hardver" (SetupDi po broju diska, `CM_Request_Device_EjectW`, razlog odbijanja u gresci). Uzivo nije
provjereno: kartica izbacena tako vraca se tek kad se citac ili kartica ponovno utaknu.
Izvedeno 2026-11-14 (korisnik: "kad se ubacuje kartica koju poznaje tray, da se ne otvara File Explorer, nego import
wizard"): nova kocka `crates/qnc-autoplay-guard`: dok radi, odgovara na pitanje Windowsa smije li AutoPlay otvoriti nesto za
ubaceni disk (`IQueryCancelAutoPlay` u running object tableu, klasni moniker `CLSID_QueryCancelAutoPlay`, vlastita nit s COM-om
i petljom poruka); odgovor daje pozivatelj. Postavke Windowsa se ne mijenjaju: kad tray ne radi, AutoPlay je kakav ga je korisnik
postavio. Tray: za disk koji je kartica poznate kamere (`qnc-card-watch` `what_is`) AutoPlay se otkaze i otvara se prozor uvoza
kao i dosad; za svaki drugi disk AutoPlay radi; odluka ide u log (`autoplay disk= card=`). Test registracije i otpustanja.
Uzivo nije provjereno.
Izmjena izgleda 2026-11-14 (korisnik, AI Media Assist: "iznad timelinea tri podjele vertikalno: lijevo media pool, desno media
pool kreiranih izjava, u srednjem dijelu gore monitor, ispod prepis odabranog fajla"; "idealno da se paneli mogu siriti po
korisnikovim potrebama"; "za QNC neka ostane stari za sada"): ugovor rasporeda grupe e (`contracts/ui/editorial.layout.json`)
ima `statements_pool` (naslov "Izjave"); tab izjava je iz lijevog poola uklonjen. `qnc-editorial-layout` (QNC-shared): grupa sa
`statements_pool` ima ploču od tri stupca iznad source timelinea (lijevo tabovi poola, kartice i traka Prijepis; u sredini
monitor, transport i desni panel grupe, tj. prijepis s tabovima Audio AI / Video AI; desno naslov i kartice izjava;
`STATEMENTS_HEAD`, `STATEMENT_CARDS`, `ColumnSizes`, `board_layout_sized`); ostale grupe i klasicni QNC nepromijenjeni.
`qnc-board` `drag_edge`: granicu stupca i granicu ispod monitora korisnik povlaci misem; velicine su izbor prozora dok radi
(egui memorija), nikad u bazi; nijedan stupac ispod desetine sirine. `qnc-editorial-blocks` crta pool izjava (klik otvara
izjavu, X je brise) i rucke. `qnc-editorial-application`: spremanje izjave prebacuje tab samo kad pool ima tab izjava. Uzivo nije
provjereno.
Popravak 2026-11-14 (korisnik: "i dalje otvara staru"): ugovor rasporeda ugradjen je u kocku (`include_str!`) iz repoa u kojem
kocka zivi, pa je program citao QNC-shared ugovor. Po pravilu zajednickih kocki (original ostaje, aplikacija uzima kopiju u
svoj direktorij) QNC-AI ima vlastitu kopiju `qnc-ai-editorial-layout` (ime knjiznice isto, `qnc_editorial_layout`); korisnik:
"stavi je u isti direktorij kao i ostale, u share, samo joj daj novi naziv": kocka je u `QNC-shared/crates/qnc-ai-editorial-layout`
i ugradjuje svoj ugovor `QNC-shared/contracts/ui/ai-editorial.layout.json` (kopija QNC-AI `contracts/ui/editorial.layout.json`); zajednicka `qnc-editorial-layout` vracena je na stanje prije tri stupca, pa je klasicni QNC
nepromijenjen. `qnc-board` `drag_edge` ostaje u zajednickoj kocki (opca, samo dodana).
Izmjena 2026-11-15 (korisnik: "nije sretno rjesenje, vratiti stari izgled, a na desnoj strani ostaviti izjave, ako postoje";
"neka ostane mogucnost promjene dimenzija svih panela, a trenutni neka bude default"): tri stupca uklonjena. Ploca je opet
standardna (lijevo monitor, tabovi i transport, media pool; desno prijepis), a desno od prijepisa je stupac izjava samo dok
postoji izjava (`qnc-ai-editorial-layout` `board_layout_with`, sirina iz ugovora `statements_pool.width` 420). Granice se
povlace misem: izmedju lijevog stupca i prijepisa, ispod monitora i pred stupcem izjava (`PanelSizes`, `drag_edge` crta crtu u
boji ruba teme, u boji fokusa dok je mis na njoj); bez povlacenja raspored je kakav ugovor kaze. Velicine su izbor prozora dok
radi (egui memorija), nikad u bazi. Vrijedi za sve forme ploce u QNC-AI (Story, S-Story, MA); klasicni QNC nepromijenjen.
Uzivo nije provjereno.
Dopuna 2026-11-15 (korisnik, AI Media Assist: "oznaceni tekst kompletan markiraj"): u prijepisu AI Media Assista tekst izmedju
IN i OUT prikazanog klipa osvijetljen je cijeli, jednom bojom (boja fokusa teme, prozirna), i razmaci izmedju oznacenih rijeci;
bez zagrada (`qnc-transcript-panel`). Uzivo nije provjereno.
Ispravak 2026-11-15 (korisnik: "samo tekst prijepisa koji korisnik odabere treba biti markiran"; "default sirinu taba
Izjava suzi na sirinu jednog postera"; "zasto su se prijepisi i AI opisi vratili na 0"): u prijepisu je oznacen samo tekst
izmedju IN-a i OUT-a koje je korisnik postavio; bez njegovih oznaka nista (`qnc-transcript`: `source_in_frame` /
`source_out_frame` projekcije, ne `visible_source_marks`, koji bez oznaka daje cijeli klip). Stupac izjava je zadano siroko
jedan poster (`statements_pool.width` 190 u oba ugovora rasporeda). Tray broji prepisane klipove baze iz baze projekta
(`read_transcribed` i gotovi ili pali u redu), ne iz reda, koji AI Media Assist cisti kad se isprazni (`qnc-card-ingest`
`progress_in`). AI opisi stoje na 0 dok SigLIP ne zavrsi, po redoslijedu. Testovi, release gradnja. Uzivo nije provjereno.
Izmjena 2026-11-15 (korisnik: "dodaj oznaku (zagradu) na pocetku i kraju selektiranog teksta, jer ne postoji indikacija je li
dvoklik prihvacen"; "nakon kreiranja izjave fokus ostaje na tekstu, ne prelazi na kreiranu izjavu"): u prijepisu AI Media
Assista tekst izmedju korisnikova IN-a i OUT-a ima crvene zagrade na pocetku i kraju uz osvijetljenu podlogu
(`qnc-transcript-panel`). Stupac Izjave je panel tipki (`Panel::Statements`, `qnc-focus-walk` `STATEMENTS`, `tab_order` grupe e
iza poola): nova izjava i klik na izjavu stavljaju tipkovnicu na stupac (okvir fokusa), kartica nove izjave je u fokusu i
dovodi se u pogled (`qnc-media-card`: kad se izabrana kartica promijeni, fokus ide na nju), strelice biraju, Enter otvara.
Testovi, release gradnja AI Media Assista. Uzivo nije provjereno.
Popravak 2026-11-15 (korisnik: "marker treba postaviti kad se napravi dvoklik, ne cekati da se odabere drugi"): prvi dvoklik na
rijec prijepisa (postavljen samo IN) odmah oznaci tu rijec zagradama i podlogom; drugi dvoklik prosiri oznaku do OUT-a
(`qnc-transcript`). Uzivo nije provjereno.
Ispravak 2026-11-15 (korisnik: "fokus se ne smije prebacivati na desni panel Izjave kad korisnik klikne na Dodaj izjavu; fokus
mora ostati na zadnjem kliknutom panelu"): Dodaj izjavu ne mijenja panel tipkovnice; nova izjava je samo izabrana u stupcu.
Klik na izjavu i dalje stavlja tipkovnicu na stupac Izjave, a klik na tekst prijepisa na source timeline (tipke teksta su tipke source timelinea; zadnji kliknuti panel).
Izvedeno 2026-11-15 (korisnik: "u tekst panelu nemamo kursora, pa ne mozemo selektirati tekst tipkovnicom"; "kocka treba biti
univerzalna, treba moci raditi u bilo kojoj formi gdje ima teksta (npr. u skripti)"): nova javna kocka `QNC-shared/crates/qnc-text-cursor`
(+ ugovor `contracts/modules/text-cursor.module.json`): kursor na bilo kojem tekstu rijeci s vremenima (retci rijeci `[from, to)`):
kursor je rijec pod playheadom (ili zadnja na koju je postavljen dok playhead ne ode drugamo), strelice lijevo/desno za rijec,
gore/dolje za redak, Shift+strelice oznacavaju od rijeci na kojoj je oznacavanje pocelo; sto oznaka znaci odlucuje pozivatelj.
U AI Media Assistu: klik na tekst prijepisa stavlja tipkovnicu na tekst (tipke su i dalje tipke source timelinea), strelice
pomicu kursor i playhead na rijec, Shift+strelice postavljaju IN/OUT od-do rijeci (`qnc-source-timeline` `select_words`), pa se
vide zagrade i podloga; klik izvan teksta ili drugi panel vraca strelice playheadu (`qnc-panel-focus` `text.rs`). Katalog: radnje
`transcript_select_left/right/up/down` (Shift+strelice) u opsegu source_timeline svih preseta, grupa pomoci "Prijepis".
Popravak usput: klik na rijec nije mijenjao panel tipkovnice (rijec se obradivala prije). Skripta jos ne koristi kocku. Testovi;
uzivo nije provjereno.
Dopuna 2026-11-15 (korisnik: "panel prijepis nemas u tab putanji"): tekst prijepisa je panel tipki `Panel::Transcript` u krugu
Taba grupe e (iza dugmadi source timelinea) s okvirom fokusa; klik na tekst ili Tab ga uzima. Strelice i Shift+strelice idu
kursoru teksta, ostale tipke (Space, I, O, Esc...) su tipke source timelinea, a tipkovnica ostaje na tekstu.
Popravak 2026-11-15 (korisnik: "kursor preskace redove teksta u prikazu"; "treba formatirati po recenicama s razmakom izmedju
recenica, nova recenica novi red"): prijepis se prikazuje po recenicama: rijeci teku preko redaka zapisa, recenica zavrsava na
rijeci koja zavrsava s . ? ! ili …, svaka recenica je svoj odlomak s razmakom izmedju (`qnc-transcript` `sentences`; rijeci
zadrzavaju svoja vremena, pa oznake, pretraga i kursor rade isto). Kursor ide po redovima kakvi se vide na ekranu: panel pri
crtanju zapisuje redove (`qnc-text-cursor` `ShownRows`, `TranscriptView.rows`), gore/dolje idu red po red; rijec kursora dovodi
se u pogled kad se pomakne. Uzivo nije provjereno.
Izmjena 2026-11-15 (korisnik: "kursor bi unutar recenice trebao skakati s razmaka na razmak, ne s rijeci na rijec"): kursor
teksta stoji na razmaku kao u editoru teksta: prije rijeci ili iza zadnje rijeci reda (`qnc-text-cursor` `Gap`), crta se kao
okomita crta (`qnc-transcript-panel`, `ShownRows` caret); strelice idu s razmaka na razmak (iza zadnje rijeci reda pa na pocetak
sljedeceg), gore/dolje na isto mjesto u redu iznad/ispod, playhead ide na vrijeme razmaka; Shift+strelice oznacavaju rijeci
izmedju razmaka gdje je oznacavanje pocelo i kursora (IN/OUT). Klik na rijec stavlja kursor ispred nje. Uzivo nije provjereno.
Promjena pravila unosa 2026-11-15 (korisnik: "velika zbrka s tab tipkovnicom; Alt + strelice za izbor panela, strelice ostaju
za setnju unutar panela; nema kruga, korisnik odredjuje gdje zeli"; "da, slazem se s prijedlozima"): mijenja zakljucano pravilo od
2026-10-20 u dijelu "Alt+ skace". Alt + strelice biraju panel u tom smjeru na ekranu (nova javna kocka
`QNC-shared/crates/qnc-panel-map` + ugovor `contracts/modules/panel-map.module.json`: najblizi panel cija je sredina u tom
smjeru, uz vise preklapanja; nema kruga). Klik bilo gdje u panelu je ista radnja (`focus_panel`, cilj panel): ploca pri crtanju
zapisuje mjesta panela (`qnc-board` `panel_places`; koja su mjesta paneli zna ugovor rasporeda, `focus_place`), a klik koji nista
drugo ne napravi postaje `focus_panel`. Skok playheada na sljedeci objekt je Ctrl+Alt + strelice (katalog QNC preseta, opsezi
source_timeline i ingest; pomoc F1). Tab i Shift+Tab ostaju kao dodatni nacin. Enter na tekstu prijepisa ide dalje od teksta, ne
na dugmad source timelinea. Vrijedi za Story, S-Story, MA i AI Media Assist (`qnc-panel-focus` `choose_panel`); Ingest ima
tipke u katalogu, ali ih njegov krug (`qnc-focus-walk`) jos ne obradjuje (sljedeci korak), a u MA Scriptu prozor medija nema mjesta
panela. Testovi; uzivo nije provjereno.
Dopuna 2026-11-15 (korisnik: "Alt+ je u redu, ali polozaj Alt tipke nije povoljan za brzi rad; Tab + strelica mi se cini
elegantniji, a ako korisnik u brzini pogrijesi manja je steta"): Tab drzan je modifikator kao Ctrl i Alt (`qnc-keyboard-shortcut`:
`"tab": true` u vezi tipke, `ShortcutEvent.tab`): Tab + strelica bira panel u tom smjeru (iste radnje `panel_*` kao Alt +
strelice, koje ostaju). Tab pritisnut sam vrijedi kad se pusti, ako uz njega nije pritisnuta druga tipka, pa i dalje ide na
sljedeci panel (Shift+Tab na prethodni). Posljedica i u klasicnom QNC-u (dijeli kocku): Tab djeluje pri pustanju, ne pri pritisku.
Popravci iz loga istog dana: Alt+lijevo s teksta islo je na source timeline (panel ispod cijele sirine racunao se "lijevo");
panel u smjeru mora biti cijeli s te strane (`qnc-panel-map`). Skok na objekt bio je jos u dva opsega na Alt; sada svugdje
Ctrl+Alt. Testovi (Tab drzan i Tab sam kroz egui okvire); uzivo nije provjereno.
Ispravak 2026-11-15 (korisnik: "kursor u tekstu koji je izmedju rijeci je indikator polozaja; ne rijeci markirati dok ne postoje
dva markera in/out"): ukida ispravak "prvi dvoklik odmah oznaci rijec": rijeci su oznacene (zagrade, podloga) tek kad postoje i IN
i OUT; polozaj pokazuje kursor teksta.
Izmjena 2026-11-15 (korisnik: "otvara se sa selektiranim tabom Sve, ali ne da se pomaknuti nigdje; trebao bi se otvarati s tabom
Prijepisi jer je njena glavna funkcija napraviti izjave iz prijepisa"): u novom projektu prijepisa i izjava jos nema, pa su ti
tabovi bili sivi (pravilo praznih tabova) i Sve je bio jedini. Ugovor rasporeda dobio je `opening_tab` (tab s kojim se forma
otvara, uvijek dostupan; `qnc-ai-editorial-layout`, `FocusLayout.opening_tab`, `FocusView.opening_tab`); grupa e (AI Media Assist)
se otvara na Prijepisima. Usput: ulazak u panel (Alt/Tab + strelica, klik) javlja i krugu tipki gdje je tipkovnica.
Izmjena 2026-11-15 (korisnik: "prozor koji daje obavijest da je baza spremna izgleda kao sistemski i ne dolazi na vrh, pa se ne
vidi"): pitanja traya (spremno za montazu / pokreni QNC, potvrde) vise nisu sistemski MessageBox nego program `qnc-ai-ask` uz
tray (`apps/qnc-ai-ask`): prozor u QNC temi, uvijek na vrhu, trazi paznju; gumbi iz rjecnika (`ask.yes`, `ask.no`, `ask.cancel`
u `contracts/wizard-text`), Enter daje zadani odgovor (kod potvrde Ne, kao prije), Esc zadnji, zatvaranje je Odustani; odgovor
ide trayu na stdout (`qnc-tray` `qnc_ask`). Kad program ne moze krenuti, pita sistemski prozor i log kaze zasto. Uzivo nije
provjereno (tray radi, pa nije izgradjen).
Popravak 2026-11-15 (korisnik: "projekt izbornik se otvori minimiziran, pa se ne vidi"): nova kocka `crates/qnc-window-front`
(prozor doveden iznad ostalih: nije minimiziran, na vrhu, fokus, trazi paznju, dok korisnik ne klikne u njega ili ode na drugi
prozor). Prozor Projekti (`qnc-ai-projects`, otvara ga tray) koristi je cim se otvori; prozor kartice (`qnc-ai-card-ingest`) je
koristi na kraju uvoza umjesto vlastite kopije istog koda. Uzivo nije provjereno.
Izvedeno 2026-11-15 (korisnik: "UI cijele aplikacije u minimalistickom premium stilu"; "ne zelim ukrase, cisto"; "kreni s temom
za QNC-AI, s primjerom"): tema QNC-AI-ja je vlastita kopija ugovora ljuske `QNC-shared/contracts/ui/ai-shell.layout.json` s cistom
grafitnom paletom (podloga 15,16,18; panel 23,24,27; aktivno 32,34,38; linija 38,40,44; tekst 237; sporedni 138,139,143; isticanje
i fokus neutralne sive 200 / 154), jedina boja ostaje crvena za IN/OUT. Ucitava je `qnc-ai-editorial-layout`, pa vrijedi za forme
ploce QNC-AI-ja (AI Media Assist kao primjer, MA, S-Story, Story); klasicni QNC i njegov `shell.layout.json` nisu dirani. Nije jos
izvedeno: boje upisane u kockama (zeleni val i trake zvuka, mjerac razine, boje trajanja pokrivalica), ljuska QNC-AI-ja, prozori
traya i kartice (`qnc-ingest-layout`), okvir fokusa jos je tanka siva crta, ne svjetlija nijansa panela. Uzivo nije provjereno.
Izvedeno 2026-11-15 (korisnik: "imamo bazu, nemamo projekt vezan za tu bazu; formi QNC AI Projekti nedostaje dugme Kreiraj novi
projekt koji poziva Ingest"; "napravi odmah u premium stilu"): baza dobiva projekt tek na Uvezi u Ingestu; kad je pokretanje QNC-a
odbijeno, baza sa 103 klipa ostala je bez projekta, a Projekti je nisu vidjeli. Prozor Projekti ima na vrhu "+ Novi projekt" (cist:
samo tekst u bojama prozora, bez okvira i pozadine, svjetliji pod misem): Ingest se otvara na najnovijoj bazi bez projekta koja
nije veza na drugu bazu (`qnc-ingest-base` `newest_without_story`), a Uvezi daje obrazac novog projekta; kad svaka baza ima
projekt, Ingest se otvara za karticu ili mapu. Tekst `projects.new` u `contracts/wizard-text`. Uzivo nije provjereno.
Popravak 2026-11-15 (korisnik: "ovo nije premium stil, a dugme Novi projekt je nevidljivo; forma mora biti jasna nekome tko prvi
put sjeda za montazu"): cista paleta upisana je i u QNC-AI-jev vlastiti `contracts/ui/shell.layout.json` (isti kao
`ai-shell.layout.json`), pa je imaju i prozori koji ga citaju: Projekti, Postavke, Ingest i prozor kartice, pitanja traya, tray i
ljuska. "Novi projekt" je jedina primarna radnja prozora Projekti: svijetli gumb s tamnim tekstom (180x38). Uzivo nije provjereno.
Izmjena 2026-11-15 (korisnik: "bijelo dugme strši, položaj neprirodan, margine, paneli, dimenzije; ako imaju tri projekta, čemu
prazni prostor ispod; logika čitanja od vrha prema dnu: ako u spisku ne nalazi projekt koji treba, šta iza toga slijedi"):
prozor Projekti se čita odozgo: naslov s pretragom, projekti, a odmah ispod zadnjeg projekta red "+ Novi projekt" iste visine kao
red projekta (tanki okvir u boji ruba, tekst u boji teksta, pod mišem ispuna izabranog reda), bez bijelog gumba na vrhu i bez
statusa "Spremno.". Prozor je visok koliko sadržaj (do 8 projekata bez trake za listanje, više se lista na istom mjestu).
`qnc-project-blocks` `show_projects` vraća i `ProjectsAlone` (red novog projekta kliknut, visina sadržaja); `qnc-project-desktop`
`with_new_label`, `take_new_asked`, `content_height`; `qnc-ai-projects` mijenja visinu prozora kad se sadržaj promijeni.
Uživo nije provjereno.
Izmjena 2026-11-15 (korisnik: AI Media Assist "ne vidim da si išta promijenio"; "da" na prebacivanje boja u temu): boje medija više
nisu upisane u zajedničke kocke nego su dio teme: trake i valovi A1/A2, uvećani val, fokus timelinea (narančasti NORM, trajanje,
uzeta oznaka), uzeta traka, zone mjerača razine i točkice i kvačica kartice (QNC-shared `qnc-desktop-theme` `MediaColors`,
`ShellColors.media`, `Theme.media`; `qnc-theme-styles` ih koristi). Ugovor ljuske bez `media` daje boje klasičnog QNC-a (nepromijenjeno);
QNC-AI (`contracts/ui/shell.layout.json`, QNC-shared `ai-shell.layout.json`) daje sive: trake [28,30,34], val [150,152,158], fokus i
uzeta traka bijelo-sivi, mjerač prigušeni zeleni/žuti/crveni, točkice sive (greška prigušeno crvena). Crveni IN/OUT, rez i greška
ostaju. Test `qnc_ai_draws_its_media_in_graphite_not_in_qncs_colours`. AI Media Assist i ostale forme ponovno izgrađene. Uživo nije
provjereno.
Popravak 2026-11-15 (korisnik nakon probe: "timeline je kaotičan, crvene linije, sive linije, strši bijeli ton, grozno"; log: klik
na A1 otvorio je prošireni prikaz trake): linije razina -18/-9/-1 dBFS i linija razine tona također su boje teme (`MediaColors`
`level_marks`, `level_curve`; klasični QNC iste kao prije). QNC-AI: linije razina gotovo nevidljive (bijele 12/20 alfa, -1 dBFS
prigušeno crvena 45), linija razine siva, trake [24,25,28], val [104,106,112], prošireni val [118,120,126]. Uživo nije provjereno.
Izmjena 2026-11-15 (korisnik: "val je u ovom obliku neprecizan i nije lako čitljiv; bolje samo amplitudu kao Premiere i Final Cut,
manje linija"; "ne trebaš pokazivati linije nivoa, nego signal koji je viši bojaj u odgovarajućoj boji"; "ostaje samo jedna linija,
za podešavanje nivoa tona"): QNC-AI crta val kao amplitudu od dna trake prema gore u dB mjerilu (-54 dBFS dno, puna skala vrh),
pa se tihi govor čita jednako kao glasan; dio jači od -9 dBFS je u drugoj boji mjerača (prigušeno žuto), jači od -1 dBFS u trećoj
(prigušeno crveno); linije razina -18/-9/-1 se ne crtaju, ostaje samo linija razine tona. QNC-shared `qnc-wave-view` `WaveShape`
(`Mirrored`, `Amplitude`), `paint_wave_shape`, `paint_level_marks_shape`, `height_of`; `TimelineTheme.wave_shape`;
`MediaColors.wave_amplitude` (zadano false: klasični QNC zadržava zrcalni val i linije razina). Test
`the_amplitude_stands_on_a_db_scale_from_the_bottom`. Uživo nije provjereno.
Popravak 2026-11-15 (korisnik: "kada se podešava nivo tona wave ne prati povećanje ili smanjenje"; log: uzeta linija razine A1 i A2
na source timelineu, strelice gore/dolje): val source timelinea (traka i prošireni prikaz) sada se množi linijom razine te trake na
svakoj slici (QNC-shared `qnc-timeline` `level_lines::with_curves`, nacrt uzete linije odmah); Wrap redovi već imaju krivulju u svom
valu i ne množe se još jednom. Vrijedi i za klasični QNC (do sada je tamo val pratio samo razinu trake). Test
`a_curve_raises_and_lowers_the_wave_under_it_only`. Uživo nije provjereno.
Izmjena 2026-11-15 (korisnik: "audio trakovima treba dodati pozadinu, ne smije biti crna jer se stapa s UI; između audio traka i
filmstripa treba linija odvajanja"): QNC-AI trake A1/A2 imaju pozadinu [36,38,43] (svjetliju od podloge), val [128,130,137],
prošireni [140,142,149], a između trake i slike je linija od 2 px u boji video trake timelinea [23,24,27] (korisnik: "ne vidim crnu liniju"; svijetlosiva 1 px se uz sliku nije vidjela) (`MediaColors.lane_divider`, `TimelineTheme.lane_divider`;
A1 iznad slike, ostale ispod). Klasični QNC bez linije, kao prije. Uživo nije provjereno.
Izmjena 2026-11-15 (korisnik: "linija koja odvaja filmstrip od tona nije vidljiva na A1, proširi je"; "ide filmstrip, linija, A1 ton;
ton se crta iznad linije"; "predi i tray u premium stilu, povećaj font"): (1) Linija između trake i slike je 3 px na rubu trake prema
slici, a val trake stoji uz nju, nikad ispod nje (prije ju je val A1, koji raste od dna, prekrivao). (2) Tray izbornik više nije
sistemski bijeli: crta ga sam tray (`crates/qnc-tray/src/menu_look.rs`, owner-draw, WM_MEASUREITEM/WM_DRAWITEM): podloga [23,24,27],
red pod mišem [38,40,44], tekst [237,237,237], stavka koja nije izbor prigušena, Segoe UI 12 pt (prije sistemskih 9 pt), redovi 26 pt.
Tray poruke (`alert.rs`) u istoj sivoj paleti. Uživo nije provjereno.
Popravak 2026-11-15 (korisnik: "prekrio si i dugmad A1 i A2, to ne smiješ"; "samo boja odabranog A1 ili A2 treba biti svijetla,
inače malo prigušena, jedino tako znamo koji wave je odabran za prikaz preko filmstripa"): linija između trake i slike ide samo preko
trake, ne preko gumba A1/A2; gumb trake koja nije uzeta ima prigušeni tekst i okvir, uzeta (val preko slike) svijetli tekst i okvir
(`MediaColors.lane_quiet`, `TimelineTheme.lane_quiet`, `LaneLook.quiet`; vrijedi i u trim zoomu). Klasični QNC bez promjene.
Uživo nije provjereno.
Izmjena 2026-11-15 (korisnik: "dugme Dodaj izjavu nema nikakav pokazatelj da je prihvatilo klik, provjeri i drugu dugmad"; "dugo se
čeka da se prikaže poster kreirane izjave, ne čekaj zapis u bazu"): (1) Gumbi QNC-AI-ja odgovaraju: pod mišem malo svjetliji, dok
se drže svjetliji, a nakon klika kratko (0,35 s) zasvijetle; pokazivač ruke (gui-kit `qnc_ui_kit::press_feedback`; chrome, jaki i
gumbi forme, gumbi docka i reda ispod monitora). Uključuje ga tema (`MediaColors.press_feedback`, QNC-AI da; klasični QNC ne).
(2) Dodaj izjavu odmah stavlja karticu izjave u stupac Izjave, sa slikom IN-a koju je monitor već prikazao (inače poster klipa),
dok se zapis piše u pozadini (AGENTS §5: klip se smije prikazati dok se sprema); red iz baze je zamijeni i zadrži tu sliku dok se
ne pročita vlastita slika izjave; neuspjeli zapis je uklanja (QNC-shared `qnc-virtual-short-cards` `saving`, `drop_saving`;
`qnc-shot-stills` `poster_now`). Aplikacijski sloj nije narastao. Testovi. Uživo nije provjereno.
Popravak 2026-11-15 (korisnik: "kreirao sam novi projekt, nije mi ponudio upis podataka o nazivu, odmah je otišao s Ingesta na Media
Assist... od iste baze se mora moći kreirati više projekata"): Uvezi iz baze koja već ima svoj projekt više ne dodaje klipove tom
projektu bez pitanja. Kao i za bazu bez projekta, nudi se nastavak projekta baze (inače zadnjeg projekta) ili novi projekt s obrascem
(`qnc-story-start` `import_asked`, `poll`). Novi projekt iste baze dobiva bazu kao jednu od svojih (`story_ingest_bases`), a baza
pamti zadnji projekt. Uz to Ingest zapisuje trajanje svakog koraka pokretanja u player log (`start-*`, `ingest-start app made`).
Uživo nije provjereno.
Izmjena 2026-11-15 (korisnik: "traje dugo i otvara postojeći projekt; baze kartica ne bi trebale biti vezane s projektima, nego projekti
s bazom"; "status baze kartica je da je baza zamjena za karticu; projekti se linkuju na baze, kao u QNC-u opcija Link"): baza kartice
više ništa ne zapisuje o projektu (tablica `ingest_base_project` i `set_project_name` uklonjeni iz koda; stari zapisi u bazama se ne
čitaju). Projekt u svojoj bazi drži baze na koje je linkan (`story_ingest_bases`, uz vrijeme zadnjeg linka); jedna baza može biti
link više projekata. `IngestBase.project_name` je projekt koji je bazu linkao zadnji, pročitan iz projekata (`qnc-ingest-base`
`takers`, `story_bases`); `last_story` je projekt koji je zadnji linkao neku bazu; otvaranje projekta (`open_story`) otvara njegovu
najnoviju bazu i bilježi je kao zadnji link. Popis Baze u Ingestu pokazuje bazu kao karticu (kamera i vrijeme), ne projekt. "Novi
projekt" iz prozora Projekti otvara Ingest za novi projekt (`qnc-ai-open` `open_for_new_story`, `QNC_NEW_STORY`): Uvezi tada odmah
otvara obrazac novog projekta, bez ponude postojećeg (`qnc-story-start`). Test u `qnc-ingest-base` (dva projekta iz iste baze, baza
bez zapisa projekta). Uživo nije provjereno; tray nije ponovno izgrađen (bio je pokrenut).
Izmjena 2026-11-15 (korisnik: "bazi trebamo dodati pored datuma i vremena kreiranja i opis... postojeće polje koje smo koristili za
naziv projekta koristit ćemo za naziv baze; polje za upis naziva baze na tray-ingest vizardu koju korisnik treba upisati prije
zatvaranja vizarda"): baza kartice ima svoj naziv i opis u vlastitoj bazi (tablica `ingest_base_info`; `qnc-ingest-base` `set_info`,
`IngestBase.title`, `description`, `shown()` = "naziv · kamera datum vrijeme"). Tray Ingest prozor (`qnc-ai-card-ingest`) ima polja
Naziv baze i Opis, zapisuje ih kad se polje napusti i pri zatvaranju; zatvaranje bez naziva se odbija uz crvenu poruku. Popis Baze u
Ingestu i tray izbornik pokazuju naziv baze uz kameru, datum i vrijeme. Nije izvedeno: opis predložen iz analize kadrova. Test u
`qnc-ingest-base`. Uživo nije provjereno.
Ispravak 2026-11-22 (audit QNC-pro docs/08, greska 12.5; tray i wizard otkljucani): filmstrip ili val klipa koji ne
uspije dva puta odustaje se za taj rad radnika (`qnc-background-jobs` `failed`, `gave_up`, `TRIES` = 2; QNC-shared).
Prije se klip s greskom vracao u red pri svakom sync-u i servis artefakata radio je do roka od 1 sata
(`worker.artifacts_timeout`). Sljedeci rad radnika (novi proces) pokusava ga ponovno. Testovi `qnc-background-jobs`
(novi `a_clip_that_failed_twice_is_given_up_until_another_project`), `qnc-filmstrip-worker`, `qnc-wave-worker`.
Uzivo nije provjereno.
Ispravak 2026-11-22 (audit greska 12.6): kopija uvoza i dovrsetak zapisa klipova cekaju samo dok player priprema ili
svira, vise ne i dok korisnik montira (korak, oznaka). Nova `qnc-playback-activity::playback_plays` (QNC-shared;
`playback_pause` ostaje za klasicni QNC); koriste je `tools/qnc-ingest-worker` (zapisi) i
`qnc-ingest-import-worker` (kopija). Test `the_copy_waits_while_a_player_plays_not_while_the_user_edits`. Uzivo nije
provjereno.
Ispravak 2026-11-22 (audit greske 12.7 i 12.13): (1) u Breaking newsu analiza kadrova zadrzava radnike i dok prijepis
radi (`tools/qnc-ingest-worker` `make_shots`: pravilo "0 radnika dok traje prijepis" vrijedi samo izvan Breaking
newsa, jer tamo prijepis ide zadnji). (2) Preview klipa ciji zapis jos nije gotov (`qnc-source-preview`
`retry_incomplete_record`): radnik se budi odmah i zatim svakih 5 s po svom satu (prije je pokusaj svakih 250 ms
pomicao isto vrijeme, pa se radnik nikad nije ponovno probudio), a klip se otvara na slici na kojoj je bio otvoren,
ne na pocetku. Testovi `qnc-source-preview`, gradnja radnika. Uzivo nije provjereno.
Ispravak 2026-11-22 (audit greska 12.1): Breaking news radi i sa sistemskim predloskom. Predlozak bez
`workspace.application_selection` (nijedan sistemski ga nema) uzima aplikacije instalirane na ovom racunalu iz kataloga
aplikacija (`data/application-catalog.json`), prvu iz svake prioritetne grupe (`qnc-breaking-news`
`installed_applications`). Prije je Breaking news s takvim predloskom javljao "the chosen template has no applications"
i nije nastajao. Test `a_template_without_applications_takes_the_first_installed_of_each_group`. Uzivo nije provjereno.
Ispravak 2026-11-22 (audit greska 12.2): brisanje projekta (`qnc-project-store` `delete_project`) najprije u jednom
koraku premjesti mapu projekta u stranu (`<mapa>.deleting-<pid>-<ms>`; dok program drzi datoteku u njoj, premjestanje
se odbija i projekt ostaje cijel), zatim potvrdi brisanje u registru, i tek onda brise datoteke. Prije su se datoteke
brisale prije potvrde, pa je greska ostavljala projekt u popisu bez datoteka. Mapa koja se nakon potvrde ne da
obrisati ostaje u strani (zapis na stderr). Testovi `qnc-project-store` (43). Uzivo nije provjereno.
Provjera 2026-11-22 (audit greska 12.3): zastita mapa vec se postavlja samo kad je nema (`icacls_has`), a sistemski
predlosci se namjerno ponovno upisuju iz seeda. Ispravljeno samo to da se `attrib +h` vise ne pokrece za svaki
projekt pri svakom otvaranju: mapa koja je vec skrivena se preskace (`set_project_hidden`, atribut iz metapodataka).
Testovi `qnc-project-store` (43).
Ispravak 2026-11-22 (audit greska 12.4): novi projekt iz Projecta s imenom koje pocinje s "Ingest" se odbija
(`qnc-project-jobs` Create, tekst `project.msg.name_is_base`), jer bi postao Ingest baza (baza se razlikuje samo po
imenu). Ingest baze i dalje nastaju kroz `qnc-ingest-base`. Test u `a_new_project_keeps_its_story_sheet_in_its_own_database`.
Odluka 2026-11-22 (audit 12.12): prozor izjave i uvecani slot su 1/13 sa svake strane, ne 70/15/15 (korisnik:
"filmstrip ima 13 slicica, pa sa svake strane, ispred IN i iza OUT, ostaje jedna slicica";
`qnc-timeline-model` `enlarged`). Raniji zapisi koji kazu 70/15/15 su zastarjeli; nije greska.
Ispravak 2026-11-22 (audit greska 12.18): poruke panela scenarija (MA Audio, MA Script) vise nisu sve crvene. Poruka
koja kaze da posao ide kako treba (izvezeno, poslano u S-Story, ponisteno, snima se, trazim pokrivalice...) crta se
obicnom bojom, ostale crveno (`qnc-script` `is_plain`, popis sifri u `plain.rs`, poruka s vrijednostima se prepoznaje
po dijelovima teksta). Test `done_and_under_way_are_plain_a_refusal_is_not`.
Ispravak 2026-11-22 (audit greska 12.16): prva snimka OFF-a dobiva ime `<projekt>_<oznaka>` samo kad nijedna datoteka
mape glasa vec ne pocinje tim imenom; inace `_2`, `_3`... (`qnc-voice-take` `free_name`). Prije je drugi OFF s istom
oznakom (profil bez rednog cuea, ili blokovi prebrojani nakon dodavanja ili brisanja) prepisivao `_T1` datoteke i
klip kataloga prvoga. Snimke koje blok vec ima zadrzavaju svoje ime. Test `a_name_whose_files_are_there_is_taken_with_a_number`.
Ispravak 2026-11-22 (audit greska 12.11): XML export vise ne pada cijeli kad neki klip nije na ovom racunalu
(kartica nije spojena). Takav klip ulazi u XML kao offline, s putanjom kakva je na kartici, pa ga program za montazu
ponovno veze po imenu; zapis `export xml offline` u player logu (`tools/qnc-export`). Gradnja; uzivo nije provjereno.
Ispravak 2026-11-22 (audit greska 12.8): kljuc (otisak) dijela prerendera sadrzi samo ono sto mijenja sliku i zvuk:
kodek, velicinu, stopu, poluslike, format zvuka i bitrate (`qnc-program-render` `Delivery::key`, QNC-shared). Prije je
sadrzavao cijeli blok exporta, pa je novi pocetni timecode, mapa exporta ili ime preseta trazio da se svi dijelovi
renderiraju iznova. Postojeci dijelovi jednom se renderiraju ponovno (novi oblik kljuca). Test
`only_what_changes_the_picture_and_sound_changes_a_units_fingerprint`. Vrijedi i za klasicni QNC.
Odluke 2026-11-22: (1) proxy nije prioritet (snimatelji ga rijetko koriste; postaje vazan tek u Intranet okruzenju
TV kuce), pa greske 12.9 i 12.20 cekaju. (2) Enter je potvrda (spremanje). (3) OFF koji nije procitan ide i u XML i u
S-Story kao prazno mjesto duljine citanja.
Ispravak 2026-11-22 (audit greska 12.14): Enter na source timelineu s uzetim IN-om ili OUT-om sprema oznaku gdje jest i
pusta je (`qnc-panel-focus` route: `keep_marks` umjesto `clear_focus`); prije ju je vracao na prvi polozaj. Esc i dalje
vraca. Testovi `qnc-panel-focus` (zlatna tablica tipki prolazi).
Ispravak 2026-11-22 (audit greska 12.17, odluka korisnika): OFF koji nije snimljen ide u S-Story kao prazno mjesto
duljine citanja, kao u Nacrtu XML (prije se izostavljao). U bazi price to je Off klipa susjednog dijela (iza, inace
ispred) s iskljucenim A1, od slike 0 i duljine u slikama price, bez provjere duljine klipa (kao pauza slozene izjave):
`qnc-program-db` `AppendSegment.pause_millis`, `qnc-script-draft` `SkeletonPart.pause_millis`, `qnc-script`
salje ga. "Posalji u Story" iz S-Storyja salje takvo mjesto opet kao pauzu (`qnc-program-segments` writes). Testovi
`an_off_not_read_yet_is_an_empty_place_of_its_reading_time_held_by_a_clip`,
`the_skeleton_is_the_script_as_story_segments_with_an_empty_place_for_an_off_not_recorded`. Napomena: klasicni QNC
(`QNC/crates/qnc-script`, zamrznut) se s danasnjim QNC-sharedom vec nije gradio (nedostaje polje `fine` u
`qnc-transcribe-run`), a sada mu treba i `pause_millis`; nije diran. Uzivo nije provjereno.
Izmjena 2026-11-22 (korisnik nakon zive probe: "ingest qnc-pro bio je znatno brzi... pravilo ocito nije bilo dobro,
koristi system koji koristi qnc-pro"): u Breaking newsu radnik (`tools/qnc-ingest-worker` `breaking_held`) radi klip
po klip kao QNC-pro: valovi i filmstrip uzimaju svaki klip cim je kopiran, nikad ne cekaju kopiju cijele kartice;
AI kadrovi kad valovi nemaju posla, SigLIP iza kadrova, opisi zadnji. Prije su filmstrip i AI kadrovi cekali kraj
kopije svih klipova (log: 118 klipova, kopija ~30 MB/s kao QNC-pro, filmstrip 0 od 118 kroz cijelu kopiju).
Brzina kopije je ista (citac kartice).
Izmjena 2026-11-22 (korisnik): u zoomu izjave (IN slika, player, OUT slika) klik na IN ili OUT sliku uzima tu oznaku i
stavlja playhead na nju, kao Ctrl+I / Ctrl+O (`select_mark_in`, `select_mark_out`); klik na srednju sliku (player)
pusta uzetu oznaku gdje jest (`zoom_save`). Prije je klik samo pomicao playhead (`qnc-program-segments`
`source_stills`, QNC-shared). Test `a_click_on_the_in_or_out_picture_takes_the_mark_the_player_lets_it_go`.
Izmjena 2026-11-22 (korisnik): uzeti IN ili OUT na source timelineu crta se crveno (`TimelineTheme.cut`), da se vidi
da je oznaka u uredivanju; prije boja fokusa (`qnc-timeline` `paint_in_out_handles`, QNC-shared).
Ispravak 2026-11-22 (ziva proba): zoom za zivu sliku (player u zoomu izjave) vise ne dekodira slike unaprijed
(`qnc-trim-stills` `ahead`); prolazi od 25 slika trcali su za playerom i usporavali prelazak s oznake na oznaku.
Ispravljeno isti dan: klik na player u zoomu izjave pusta oznaku, playhead ide na IN, a zoom ostaje otvoren bez uzete
oznake dok se ne zatvori s Esc ili Zatvori (`qnc-program-segments` `statement_zoom`, `close_statement_zoom`;
`qnc-panel-focus` `zoom_save` s vrijednoscu IN). Test `a_statements_zoom_stays_open_after_its_mark_is_let_go_until_it_is_closed`.
Izmjena 2026-11-22 (korisnik: "pokušaj srediti prijepis.. nova rečenica novi red"): baza ingest projekta (samo čitanje) pokazala je da retci hrvatskog modela (wav2vec2) nemaju točke, pa su se u panelu prijepisa rečenice lijepile preko pauza u dugi odlomak. Rečenica (novi red u panelu prijepisa) sada završava i na pauzi između riječi od 0,7 s (`SENTENCE_PAUSE_SECONDS`, u slikama klipa iz timecodea) i kad novi redak motora počinje velikim slovom (`qnc-transcript` `sentences(lines, pause)`, `sentence_pause`). Točka, upitnik i uskličnik i dalje završavaju rečenicu. Test `without_stops_a_pause_or_a_new_line_with_a_capital_ends_a_sentence`. Uživo nije provjereno.
Popravak 2026-11-22 (korisnik: "istraži i popravi spajanje... zadržati paraketovu interpunkciju, a wav2vec dorađuje overwrite riječ o riječ"): ispravak Parakeetova prijepisa hrvatskim modelom (`qnc-transcript-db` `corrected`, sada modul `correct.rs` u QNC-shared) dodjeljivao je riječi samo po vremenu u koje padaju: riječ hrvatskog modela izgovorena malo ranije išla je prethodnoj Parakeetovoj riječi, a njezina je ostala, pa je riječ bila dvaput ("A bit Bit će", "Pa Pa"). Sada se dva popisa riječi poravnavaju cijeli, po tekstu (sličnost slova) i vremenu (najviše 1,5 s između sredina): poravnata Parakeetova riječ dobiva riječ hrvatskog modela s Parakeetovim velikim slovom, interpunkcijom i vremenom; riječ koju hrvatski model nije čuo ostaje; riječ koju Parakeet nema ulazi u svoj redak po vremenu, malim slovom unutar rečenice. Slova slijepljena sa znamenkama u izlazu hrvatskog modela ("tih120") dijele se u dvije riječi. Ponovni prijepis istog dijela oslanja se i na već ispravljeni tekst (`qnc-transcribe-run` `corrected_by_fine`), pa drugi prolaz ne gubi interpunkciju. Postojeći prijepisi se ne mijenjaju dok se taj dio ne prepiše ponovno. Testovi `the_fine_words_correct_the_rough_ones_and_keep_their_sentences`, `a_fine_word_a_little_off_its_rough_one_overwrites_it_and_is_not_there_twice`. Uživo nije provjereno.
Izvedeno 2026-11-22 (korisnik: "u formi Postavke dodati putanju Externog AI Agenta i LLM modela, te putanju importa iz, ili kroz čitač kartica spojen na udaljenoj lokaciji"; odluke: AI agent je adresa AI servera, LLM se zasad samo zapisuje, čitač je mrežna dijeljena mapa): forma Postavke (QNC-AI Settings) ispod orkestratora ima blok `qnc-machine-settings-view` (+ nove kocke `qnc-llm-place` i `qnc-card-readers`). Vanjski AI agent: adresa:port, otisak certifikata i token AI servera ovog računala (`qnc-ai-place` `set_server_of` u QNC-shared, datoteka `data/ai-place.json`; prazna adresa briše postavku i AI radi na ovom računalu). LLM model: putanja ili adresa, samo se zapisuje u `data/llm.json` (QNC-AI ga još ne koristi). Čitači kartica na mreži: naziv i dijeljena mapa (npr. `\192.168.100.28\kartica`) u `data/card-readers.json`; svaki je izvor Ingesta `qnc://lan/<host>/source/reader-<naziv>` (`qnc-source-bindings` `with_card_readers`, u `load`, s probeom lokalnih izvora), pa ga Ingest pokazuje pod LAN i Select ga čita kao karticu (mapa se samo čita); pogrešna postavka čitača se zapisuje u log, ostali izvori ostaju. Postavke AI-ja se pišu na Spremi, čitači odmah na Dodaj i Ukloni. Testovi `qnc-ai-place`, `qnc-llm-place`, `qnc-card-readers`, `qnc-source-bindings` (`a_card_reader_on_the_network_is_a_lan_source_read_from_its_folder`). Uživo nije provjereno; dijeljenje kartice na Jetsonu (Samba) još nije postavljeno.
Popravak 2026-11-22 (korisnik: "dodao sam jetson, pogledaj log"; Ingest LAN: "Nema podešenih LAN izvora"): izvor čitača imao je u adresi naziv računala s točkama (`qnc://lan/192.168.100.28/...`), a izvor smije imati samo slova, znamenke, `-` i `_`, pa se cijeli popis izvora nije učitao i Ingest je ostao na starom bez riječi. `qnc-card-readers` `host`: točka i drugi znakovi postaju `-` (`qnc://lan/192-168-100-28/source/reader-jetson`); Ingest sada pokazuje grešku kad se izvori ne mogu pročitati (`qnc-ingest-application` `browse.rs`). Primjer `qnc-ingest-select/examples/sources.rs` (samo čitanje) ispisuje izvore taba kao Ingest. Test `the_source_of_a_reader_shared_by_an_address_is_a_valid_source_reference`; provjereno na ovom računalu: LAN pokazuje Jetson.
Popravak 2026-11-22 (Ingest LAN, Jetson: "Source entry not found"): čitač izvora (`qnc-source-reader`, QNC-shared) mapu lista kroz `cap-std`, a `cap-std` dijeljenu mapu mreže (`\192.168.100.28\kartice`) ne zna izlistati (datoteke otvara). Kad `cap-std` mapu ne izlista, lista je običan sustavski poziv nad mapom izvora i provjerenom relativnom putanjom (bez `..`); ostalo čitanje ostaje kroz `cap-std`. Kocke kamera nisu mijenjane: kartica s mreže prolazi isti Select (FX6 profil, MEDIAPRO.XML). Primjeri `qnc-source-reader/examples/list_root.rs` i `qnc-ingest-select/examples/sources.rs` (samo čitanje); provjereno: Jetson se otvara, vide se `kartica` i `XDROOT`. Na Windowsu pristup dijeljenoj mapi treba biti spremljen u upravitelju vjerodajnica (`cmdkey`), jer `net use` vrijedi samo u svojoj sesiji. Na Jetsonu (bez monitora) kartica se montira sama samo za čitanje u `/media/mironik/kartica` (udev pravilo + usluga `qnc-kartica@.service`), Samba je dijeli kao `kartice`.
Izmjena izgleda 2026-11-22 (korisnik: "za Uvoz iz direktorija napravi manji prozor", "sam ću podešavati"; "razmakni tabove izvora"): prozor kartice traya dok se bira direktorij ima svoju veličinu iz datoteke izgleda forme (`contracts/ui/forms/card-ingest.look.json`: `browser_width` 540, `browser_height` 520; podešava se uređivačem izgleda), a kad uvoz krene vraća se na `window_width`/`window_height` (`qnc-form-look` `window_of`). Tabovi izvora (Računalo, LAN, Internet, Baze) u Ingestu imaju razmak 28 (`qnc-dir-browser-panel` `show_with_confirm_spaced`, `BrowserStyle.kind_gap`; ostali preglednici zadržavaju 10). Uživo nije provjereno.
Popravak 2026-11-22 (korisnik, kartica s Jetsona: "postere koji se učitaju za sekundu on nakon tri minute nije učitao"; "materijal mora na laptop": Jetson ne dekodira XAVC 4:2:2 10-bit, pa nema Net načina, kopija ide na laptop): posteri (207 sitnih datoteka) i kopija originala krenuli su istodobno preko istog Wi-Fi-ja (~35 MB/s), pa su posteri čekali iza kopije oko tri minute. Pozadinski radnik sada kopiju originala pokreće tek kad su posteri gotovi (`tools/qnc-ingest-worker` `run.rs`, korak Import čeka `not_done(Posters)`), a posteri kartice kopiraju se po četiri istodobno i svaki se upisuje čim stigne (`qnc-missing-posters` u QNC-shared). Brojke prozora uvoza su ispravne (prozor čita prikvačenu bazu `QNC_WORK_PROJECT`); `qnc-work-progress/examples/progress.rs` prima i id baze. Uživo nije provjereno.
Popravak 2026-11-22 (korisnik: "krivi selekt klipova, nije originalna kocka, uvoziš i klipove i proxy"): na Jetsonu je Odaberi kliknut na korijenu dijeljene mape (`reader-jetson`), a kartica je u podmapi `kartica`; Select je karticu tražio samo u odabranoj mapi i iznad nje, pa je svaku video datoteku (MXF originale i `Sub/*S03.MP4` proxyje) uzeo kao zaseban klip, a postere radio dekodiranjem preko mreže. Sada, kad u odabranoj mapi ni iznad nje nema kartice, Select je traži i u podmapama do dvije razine (najviše 64 mape, bez sistemskih), pa radi prava kocka kamere (`qnc-ingest-select` `scan.rs` `folders_below`). Test `failed_probe_is_durable_and_never_retried` pada i bez ove izmjene (postojeći kvar). Uživo nije provjereno.
Popravak 2026-11-22 (Administracija: "Ingest baza ... nije obrisana: NoOwner" nakon što je baza već obrisana): bazu su istodobno brisali prozor uvoza i Administracija; Administracija je stigla druga i bez zapisa o vlasniku javila sirovu oznaku. Baza koje više nema sada je obrisana bez greške (`qnc-base-admin` `delete`).
Izvedeno 2026-11-22 (korisnik: "i dalje ne zna koja je kamera, koji je serijski broj kartice"): kartica u čitaču na mreži je kartica kao ona u ovom računalu. Čitač montira svaku karticu u mapu nazvanu po serijskom broju njezina volumena (exFAT UUID, `A815-5186`; isti broj koji Windows čita kad je kartica u laptopu), pa `qnc-card-readers` `cards`/`mounted_and_cards` takvu mapu daje kao volumen ovog računala (`qnc://local/source/volume-<serijski>`, korijen je mreža). Koriste ga izvori (`qnc-source-bindings` `load`), popis kartica s kamerom i ranijom bazom (`qnc-attached-cards`), tray (`qnc-card-watch` `with_root`) i preglednik Selecta (mapa na mreži je spojena). Ista kartica je isti izvor gdje god je utaknuta. Na Jetsonu treba montiranje po UUID-u (udev + usluga). Uživo nije provjereno.
Izmjena 2026-11-22 (korisnik: kartica s Jetsona pod Računalo s punim nazivom, pod LAN samo kao mapa): kartica ovog računala u čitaču na mreži prikazuje se pod tabom LAN (`qnc-dir-browser` `BrowserSource::on_tab` u QNC-shared, `qnc-ingest-select` `on_network`), i dalje je isti izvor `volume-<serijski>`. Duga putanja ovog računala (`\?\C:\...`, mapa baza) nije mreža (test `a_share_is_on_the_network_a_long_path_of_this_computer_is_not`).
Izmjena 2026-11-22 (korisnik: LAN popis "ovo je zbunjujuće": "Jetson 0473-9A66 · Sony ILME-FX6V | 04739a66" i "Jetson | jetson"): kartica u čitaču na mreži zove se po čitaču ("Jetson", uz nju kamera i serijski broj), a cijela dijeljena mapa čitača ne nudi se dok u njemu ima kartica i nema svoju oznaku (`qnc-card-readers` `cards`, `qnc-source-bindings` `with_card_readers`; veza izvora ostaje za ono što je s nje uzeto).
Popravak 2026-11-22 (log: tray je prepoznao karticu u Jetsonu i napravio bazu po kameri, a prozor uvoza 20 puta tražio karticu među diskovima i krenuo s 0 klipova): automatski izbor kartice (`qnc-card-autoselect`) karticu koju ne nađe traži naizmjence pod LAN i među diskovima računala, dok je ne nađe ili istekne vrijeme traženja; kartica čitača na mreži je pod LAN.
Izmjena 2026-11-23 (korisnik: "iza dugmeta Dodaj izjavu dugme Dodaj Složenu izjavu, iza nje Ažuriraj, a iza njega Idi na Skript (OFF)"): AI Media Assist (grupa e, raspored `QNC-shared/contracts/ui/ai-editorial.layout.json`, koji forma ugraduje; prvo je greskom ureden `contracts/ui/editorial.layout.json` i vracen) u zaglavlju source timelinea ima redom Dodaj izjavu, Dodaj složenu izjavu (`script_subsegment`), Ažuriraj, Idi na Script (OFF) (`go_to_script`, katalog bez tipke). Forma koja ima gumb Dodaj složenu izjavu piše scenarij projekta i kad ne pokazuje njegov panel (`qnc-panel-focus`: komad scenarija iz gumba), pa MA Script složenu izjavu čita iz baze. Idi na Script otvara MA Script (`qnc-ai-open` `go_to_script`, isti QNC korijen), AI Media Assist ostaje otvoren; greška je crvena traka. Tekstovi `script.add_subsegment`, `script.go_to_script` (QNC-AI i QNC-shared). Uživo nije provjereno.
Popravak 2026-11-23 (korisnik: "opet experiment... traži kako je dogovoreno da se radi složena izjava"): Dodaj složenu izjavu u AI Media Assistu vraćena je na dogovor od 2026-11-19 (vraćen 2026-11-20 sa cijelim popodnevom): svaka izjava može postati složena; gumb (`statement_add_part`) dodaje IN/OUT prikazanog klipa kao novi dio izabrane izjave (`virtual_shot_parts`, QNC-shared b43487c, b0593ed, 5c2d6ea), siv dok izjava nije izabrana; izjava drži samo IN/OUT dijelova, bez teksta; klik na izjavu s više dijelova svira i pokazuje dio po dio kao pokrivalice (`qnc-side-pieces` `statement.rs` kroz `qnc-subsegment-edit`, commit 0ff547c). Današnji pokušaj (scenarij u AI Media Assistu iz gumba `script_subsegment`) uklonjen. Uživo nije provjereno.
Izmjena 2026-11-23 (korisnik: "naredni odabrani tekst u prijepisu dodaje nastavak na tu izjavu, rez se može napraviti SMOOTH, BLIC, CAT"; odluke: svaki nastavak gumbom, vrsta reza odmah pri dodavanju, Blic je bijeli bljesak), korak 1: izabrana izjava + označeni tekst u prijepisu + Dodaj složenu izjavu otvara prozor "Spoj s prethodnim dijelom" s Rez (Cut, predložen), Smooth, Blic i Odustani; dio se upisuje tek na odgovor, s vrstom spoja (`qnc-virtual-shots` `JoinKind`, stupac `virtual_shot_parts.join_kind`, zadano cut; `qnc-short-save` `JOIN`, `JOIN_CANCEL`). Sviranje Smootha i Blica nije izvedeno (koraci 2 i 3): dok nisu, svaki spoj svira kao rez. Uživo nije provjereno.
Popravak 2026-11-23 (korisnik, slika: složena izjava bez filmstripa i vala; "ispred prvog dijela izjave treba biti 1/13 timeline i iza zadnjeg dijela 1/13, kao što je na Izjavama"): izjava s više dijelova otvarala se bez projekta, pa čitač valova i filmstripa nije postavljen; sada `statement.rs` daje projekt previewa (`qnc-source-preview` `project_id`). Ispred prvog i iza zadnjeg dijela je klip u duljini 1/13 prozora (koliko klip ima), bez trake trajanja i rubova, zatamnjen kao izvan IN/OUT izjave (`SubsegmentView.margins`, `qnc-subsegment-panel`); izjava se otvara s playheadom na IN-u prvog dijela. Uživo nije provjereno.

Izmjena 2026-11-23 (korisnik: "Pley izjava i Složenih izjava ide od IN do OUT izjava"): jedno pravilo playa od IN do OUT,
nova `qnc-source-panel` `RangePlay`. Kad je izjava prikazana (prozor 1/13), play koji krene izvan njezina IN..OUT najprije
skoci na IN, a play koji prijede OUT stane na OUT (playhead ostaje na OUT-u, sljedeci Space opet krece od IN-a). Isto vrijedi
za izjavu s vise dijelova: play krece od IN-a prvog dijela i staje na OUT-u zadnjeg, rubovi 1/13 se ne sviraju
(`qnc-side-pieces` `statement.rs`). Obican klip bez izjave radi kao prije (play prije OUT-a staje na OUT-u, s OUT-a svira
dalje). Testovi `qnc-side-pieces`, `qnc-source-timeline`; test `qnc-source-panel`
`undo_puts_only_the_taken_mark_back_where_it_was` pada i bez ove izmjene. Uzivo nije provjereno.

Izmjena 2026-11-23 (korisnik: "klik na traku trajanja selektira odabrani slot, to treba obvezno raditi u zoomu"; "ZUM i kod
Složene izjave treba imati centralno Player kao što je i kod izjave"; log: klik na traku u zoomu slao je `subsegment_select`,
ali je uzeti rub ostajao i nista se nije vidjelo): zoom dijela slozene izjave je kao zoom izjave: IN slika dijela | Player
(slika na playheadu) | OUT slika dijela, ispod IN i OUT traka trajanja slota (`qnc-subsegment-edit` `view::part_zoom`).
Otvara se kad se uzme vlastiti rub dijela i ostaje otvoren (`zoom_part`) dok ga Esc bez uzetog ne zatvori; klik na IN ili OUT
uzima taj rub (nikad roll), klik na Player sprema i pusta uzeti rub i stavlja playhead na IN dijela, klik na traku bira slot
i zoom pokazuje taj slot (uzeti rub drugog dijela ili cijeli rez najprije se spremi). Cijeli rez spoja (roll) i ton spoja i
dalje imaju zoom s dvije slike spoja. Isto u MA Scriptu (ista kocka). Testovi `qnc-subsegment-edit`, `qnc-side-pieces`,
`qnc-script`. Uzivo nije provjereno.

Dopuna 2026-11-23 (korisnik, slika zooma s dvije slike: "i dalje ne vidim monitor-player u sredini kao sto ima Izjava"; log:
desni klik na spoj uzeo je cijeli rez `1:cut`, a zoom cijelog reza imao je samo dvije slike): i zoom cijelog reza spoja ima Player
u sredini: OUT zadnja prethodnog dijela | Player (slika na playheadu) | IN prva sljedeceg (`view::subsegment_zoom`). Klik na
Player sprema rez, rez ostaje uzet, playhead ide na rez. `qnc-trim-overlay` (QNC-shared): Player u sredini nije strana reza
(nema crveni okvir fokusa, linija reza ide izmedju dviju strana). Test zooma spoja prilagoden. Uzivo nije provjereno.

Popravak 2026-11-23 (korisnik: "nema playera"; log: `trim-stills asked [Player @318 ...]` svaku slicicu nova slika dok svira,
dekodiranje ne stize i prozor je crn): Player u sredini zooma slozene izjave dobiva sliku monitora kao zoom izjave
(`qnc-subsegment-edit`: `trim_stills.fill(.., preview.shown_picture())`, prije `None`). Uzivo nije provjereno.

Popravak 2026-11-23 (korisnik: "u zoomu SLOT krivo, analiziraj kakvo treba biti ponasanje slota"; log: s uzetim cijelim rezom
`1:cut` lijevi klik na desnu traku je spremio rez i prebacio zoom na IN | Player | OUT dijela 2, drugi klik vise nista): po
zapisanom pravilu slota (5. i 9. 11.) lijevi klik na traku u zoomu bira slot te strane reza, zoom ostaje na istom rezu, nista se
ne sprema ni ne zatvara; dok uzeto nije pomaknuto izbor ga zamjenjuje vlastitim rubom tog slota (lijeva traka OUT slota prije
reza, desna IN slota poslije), pa strelice produljuju ili skracuju samo taj slot; pomaknuto ceka Enter. Zoom uvijek pokazuje rez
koji se uredjuje: strana prije | Player | strana poslije (zoom jednog dijela IN | Player | OUT iz prethodnog koraka uklonjen).
Klik na Player sprema uzeto, ostaje uzeto, playhead na rez. Desni klik na traku i dalje uzima slot i njegov blizi rub.
Uzivo nije provjereno.
Izmjena 2026-11-23 (korisnik: "kad se lijevim klikne na Player, lijeva slicica prikazuje IN prvog dijela izjave, a desna OUT
izjave; kad se klikne na SLOT uzima se taj slot, lijeva slicica IN odabranog slota, desna OUT; isto za naredni slot; klik na
sliku uzima marker: lijeva IN, desna OUT"): zoom vlastitog ruba slozene izjave (i izjave od vise dijelova u AI Media Assistu)
pokazuje doseg: cijelu izjavu ili jedan slot (`qnc-subsegment-edit` `Scope`, `view::scope_zoom`). Lijevo IN dosega (prva slika
prvog dijela), u sredini Player, desno OUT dosega (zadnja slika zadnjeg dijela); klik na Player je cijela izjava, klik na traku
trajanja je taj slot (i na timelineu dok je zoom otvoren), klik na sliku uzima taj marker (lijeva IN, desna OUT), uzeti je
uokviren. Pomaknuti rub upise se prije promjene dosega. Rub uzet izvan dosega postavlja njegov slot. Rubovi 1/13 izjave nisu
slotovi (`set_margins`; klik na njih ne radi nista). Enter i Esc zatvaraju zoom; Spremi ga ostavlja. Roll cijelog reza i J/L
spoja zadrzavaju zoom spoja. Test `the_zoom_of_a_scope_shows_its_in_the_player_and_its_out_and_a_picture_takes_that_marker`.
Uzivo nije provjereno.
Popravak 2026-11-23 (korisnik: "cilj mi je bio da shvatis razliku izmedju klika na slicicu i klika na traku u boji koja
pokazuje simbolicno trajanje slota"; log: klik na traku pretvarao je uzeti rez u rub tog slota, a klik na traku istog slota
ispustao marker): u zoomu slozene izjave klik na sliku uzima njezin marker (lijeva IN, desna OUT), a klik na traku trajanja
(u zoomu ili na timelineu dok je zoom otvoren) uvijek bira taj slot i nikad ne uzima marker: pomaknuti rub ili rez upise se,
marker se pusta, zoom pokazuje IN i OUT tog slota. Uklonjeno pretvaranje trake u rub slota (pravilo od 5. i 9. 11. za slozenu
izjavu). Ostali slotovi biraju se trakama timelinea, ne dodatnim slikama u zoomu. Uzivo nije provjereno.
Izmjena 2026-11-23 (korisnik: "slozenu izjavu slazes kao pokrivalice, to je greska; slozene izjave su flat, nemaju podlogu
segmenta"): timeline slozene izjave (`qnc-subsegment-panel`) vise ne crta dijelove kao segmente s podlogom ispod traka
(virtualni spanovi uklonjeni, bez zatamnjene podloge): dijelovi su jedan red klipova, svaki sa svojim filmstripom, valom A1
i trakom trajanja svog slota. Dvoklik na A1 vise ne otvara dio kao segment; dvoklik na sliku i dalje povecava dio. Uzivo nije
provjereno.
Izmjena 2026-11-23 (korisnik: "slozena izjava je vise izjava u jednom prikazu"): svaki dio slozene izjave je izjava sa svojim
IN-om i OUT-om. Spoj dvaju dijelova vise nije jedan zajednicki rez: desni klik (i desni klik na sliku zooma) prije spoja uzima
OUT dijela prije, od spoja IN dijela poslije (`qnc-subsegment-edit` `nearest_edge`, nikad `cut`); roll dvaju dijelova vise se
ne uzima misem. J/L tona spoja ostaje. Testovi prilagodjeni. Uzivo nije provjereno.
Izmjena 2026-11-23 (korisnik: "kad se promijeni duljina slota ili mjesto markera to treba biti vidljivo odmah, kao kad se
montira u timelineu"; log: AI Media Assist, IN drugog dijela pomican strelicama, Spremi tri puta): (1) nacrt ruba dijela je
timeline: dijelovi iza pomaknutog ruba pomicu se s njim odmah (`qnc-subsegment-edit`; uklonjeno pravilo od 4. 11. da ostali
dijelovi stoje do Entera). (2) U AI Media Assistu ono sto Enter ili Spremi zadrze ostaje u prikazu izjave
(`qnc-side-pieces` `statement.rs`: blok izjave postaje zadrzani nacrt, rubovi 1/13 ostaju uz prvi IN i zadnji OUT; prije se
vracalo na staro jer se upis bacao). U bazu izjava se jos ne zapisuje. Uzivo nije provjereno.
Popravak 2026-11-23 (korisnik: "klik na player-monitor u sredini zooma treba postaviti playhead na IN prvog klipa bez obzira sto
je prije bilo odabrano"; log: klik je stizao i prebacivao na cijelu izjavu, playhead je ostajao): klik na Player u zoomu slozene
izjave uz cijelu izjavu stavlja playhead na IN prvog dijela (rubovi 1/13 nisu dijelovi). Uzivo nije provjereno.
Popravak 2026-11-23 (korisnik: "otkazuje poslusnost, izgubi se"; log: s uzetim IN-om drugog dijela klik na A1 u zoomu uzeo je
J/L tona spoja, zoom se prebacio na stari zoom spoja, Player je tada samo spremao, a klik na sliku uzimao sliku spoja, pa se iz
zooma nije moglo izaci): vlastiti rub dijela je rub izjave; A1 u zoomu i Ctrl+1 uzimaju zvuk tog dijela, nikad J/L spoja.
J/L spoja uzima se samo uz cijeli rez spoja (koji se misem vise ne uzima). Zoom dosega ostaje. Uzivo nije provjereno.
Izmjena 2026-11-23 (korisnik: "to mozemo imati kao postavku u Postavkama, na taj nacin nista nije hardkodirano"; Lokalno -
Story otvara Ingest QNC-AI-ja): forma koju nacin rada traya otvara nakon ingest Wizarda i na "Otvori aplikaciju" je postavka
racunala `data/tray-forms.json` (`qnc-tray-mode` `Forms`, `Opens`: program iz kataloga aplikacija i argumenti), ne kod; nacin
bez upisa ne otvara nista. Tray i prozor uvoza nisu mijenjani (`Mode::opens` cita postavku). Ovo racunalo: Breaking news AI
Media Assist na tabu All, Story Ingest QNC-AI-ja, Mreza nista. Test. Uzivo nije provjereno.
Izmjena 2026-11-23 (korisnik: "prvo sto trebamo je i postavke pretvoriti u kocke, najprije ono sto trenutno vec koristimo";
"forma postavke se slaze od kocaka"; otkljucani tray i `qnc-project-blocks`): forma Postavke QNC-AI-ja slaze kocke redom koji
pise u `contracts/ui/settings.layout.json` (`blocks`: locations, ai_share, ingest_orchestrator, ai_server, card_readers,
templates; nepoznat naziv je greska). `qnc-machine-settings-view` razdvojen u dvije kocke: `qnc-ai-server-view` (AI server i
LLM) i `qnc-card-readers-view` (citaci kartica); ono sto obje crtaju isto je `qnc-settings-block` (naslov s napomenom, polje,
poruka). `qnc-project-blocks`: `SettingsBlock`, `settings_block`, `templates` (template i Advanced); lokacije vise ne crtaju
ostale dijelove. Redoslijed i izgled isti kao prije. Test. Uzivo nije provjereno. Sljedece: kocka postavki traya s kvacicama
za stavke izbornika (korisnik: "u postavkama trebaju biti checkboxovi za postavljanje onoga sto ce se vidjeti u trayu").
Izvedeno 2026-11-23 (korisnik: "sadrzaj traya nije hardkodiran, i njega cemo kreirati u Postavkama"; "u postavkama trebaju
biti checkboxovi za postavljanje onoga sto ce se vidjeti u trayu"; otkljucan tray): nova kocka `qnc-tray-menu` (+ postavka
racunala `data/tray-menu.json`: skrivene stavke; bez postavke vide se sve, Izlaz uvijek) i nova kocka Postavki
`qnc-tray-settings-view` (kvacica za svaku stavku izbornika traya, upis odmah; za svaki nacin rada forma iz kataloga aplikacija
ili Nijedna i njezini argumenti, upis na Spremi u `data/tray-forms.json`). Blok `tray` u `contracts/ui/settings.layout.json`.
Tray slaze izbornik iz postavke i cita je ponovno svake 2 s (promjena u Postavkama vidi se bez ponovnog pokretanja).
Tekstovi `settings_tray.*`, `tray.status_item` (en, hr). Prozor uvoza i AI Media Assist nisu mijenjani. Test. Uzivo nije
provjereno.
Izvedeno 2026-11-23 (korisnik: "postavke trebamo graditi od kraja, a to su Export postavke; dvije vrste exporta: export file i
export XML; za export file vise templatea, obrazac za kreiranje korisnickih postavki koristeci nase predefinirane postavke;
samostalna kocka koja ima svoj GUI koji se poziva iz forme Postavke"; "na racunalu"; "sve sto je potrebno za postavke exporta
gotovog priloga"; "svaka postavka samostalni json, kako bi se mogle lako prenositi na druga racunala"): nova kocka
`qnc-export-templates` (predlosci racunala, svaki zasebna datoteka `data/export-templates/<id>.qncexport` (JSON): naziv, preset od kojeg je
napravljen, `export.*` vrijednosti; gotovi preseti iz `contracts/export_profiles.json` nikad se ne prepisuju, id koji bi bio
id preseta dobiva `_own`) i polja predloska kao ugovor `contracts/export-template-fields.json` (grupe: slika i spremnik, zvuk,
predaja, export XML; izbor nudi vrijednosti koje gotovi preseti imaju, broj i tekst se upisuju, sklopka). Nova kocka Postavki
s vlastitim prozorom `qnc-export-templates-view`: u formi jedan redak (broj predlozaka, Uredi...), u prozoru popis vlastitih i
gotovih preseta kao polazista, naziv, polja po grupama, Spremi, Obrisi. Blok `export` u `contracts/ui/settings.layout.json`.
Tekstovi `export_template.*` (en, hr). Test. Uzivo nije provjereno. Nije izvedeno: export prozor price jos ne nudi predloske
racunala (cita gotove presete i vlastite iz projekta).
Izvedeno 2026-11-23 (korisnik: "povezi predloske s export prozorom u Storyju, dodaj svugdje nase ekstenzije"): (1) export
predlosci racunala ulaze u Storyjev prozor exporta i u alat exporta kao postavke exporta projekta
(`qnc-export-templates` `with_templates`: dodaje ih u `custom_presets` vrijednosti koja se predaje, projekt se ne pise;
`qnc-segments-keys` `export`, `tools/qnc-export` `--render`); test. (2) Postavke racunala koje su samo QNC-AI-jeve imaju svoje
ekstenzije (JSON unutra): `tray-mode.qnctray`, `tray-menu.qnctray`, `tray-forms.qnctray`, `card-readers.qncreaders`,
`llm.qncllm`, `ingest-orchestrators.qncingest`, export predlosci `.qncexport`; postojece datoteke ovog racunala preimenovane.
Nije izvedeno: postavke koje dijele QNC i QNC-AI kroz zajednicke kocke (`ai-place.json`, `ai-share.json`, `ui-language.json`,
`ingest-bases.json`, `ingest-transport.json`, `mouse-wheel.json`, `voice-input.json`, AI predlosci) - to bi mijenjalo i klasicni
QNC. Uzivo nije provjereno.
Izmjena 2026-11-23 (korisnik: "forma treba imati fiksne dimenzije koje je moguce editirati preko skrivene tocke"; snimka:
prozor export predlozaka sirio se preko lijevog ruba ekrana, polja predaje i XML-a odrezana; predlozak nije spremljen jer
naziv nije upisan): prozor export predlozaka ima fiksnu velicinu i sirinu popisa iz rasporeda Projecta
(`export_templates_window`: width, height, list_width), koje uredjuje editor izgleda Postavki (skrivena tocka; vrijednosti
`export_window_width`, `export_window_height`, `export_list_width` u `contracts/ui/forms/settings.look.json`). Polje naziva ima
napomenu da Spremi trazi naziv. Uzivo nije provjereno.
Izmjena 2026-11-23 (korisnik, snimka: "ne vidi se cijela forma, postavi je na sredinu ekrana; lijevi dio je uzak, ne vidi se
naziv i skrivena tocka nije dostupna; XML isto postavi u lijevi izbornik i linijom ga odvoji od enkode postavki"): prozor
export predlozaka je vlastiti prozor (viewport) na sredini ekrana s vlastitom naslovnom trakom; njegova skrivena tocka otvara
njegov editor izgleda (`contracts/ui/forms/export-templates.look.json`: sirina, visina, sirina izbornika, stupac oznaka,
margina; fiksna velicina). `qnc-title-bar` `with_look_of`, `qnc-form-look` `ask_editor_of`, `editor_of_own` (drugi prozor
programa otvara samo svoj editor). Mjere iz rasporeda Projecta iz prethodnog koraka uklonjene. Export XML je zasebna postavka
racunala (`data/export-xml.qncxml`, `qnc-export-templates` `xml_fields`, `xml`, `save_xml`; ugovor polja `xml`), u lijevom
izborniku ispod crte. Uzivo nije provjereno.
Izmjena 2026-11-23 (korisnik, snimka: "pogledaj poravnanje u postavkama, treba biti stilski isto, ne mozes mijenjati; treba
dodati i sirinu desnog panela i druge mjere"): polja prozora export predlozaka (i naziv) crta ista mreza kao napredne postavke
(`qnc-settings-form` `field_grid`: oznaka iznad polja; grupe kao odjeljci `qnc-settings-rows` `section` s crtom), sklopka
ispod mreze. Izgled prozora (`export-templates.look.json`): sirina i visina prozora, sirina izbornika lijevo, sirina desnog
panela, margina, velicina slova oznaka, najmanja sirina polja, razmak polja, visina polja. Polja sirina, visina, bitrate,
frekvencija i broj kanala su cijeli brojevi. Napomena: ovom izmjenom prepisana je datoteka izgleda koju je korisnik dvaput
spremio editorom (njegove mjere nisu sacuvane). Uzivo nije provjereno.
Izvedeno 2026-11-23 (korisnik: "idemo dalje rjesavati postavke, sljedece neka budu AI postavke isto samostalna forma"; "dodaj
sve sto imamo i sto je planirano: AI predlosci, AI motori, AI server, LLM i AI mapa, oznake kadrova"), korak 1 od 3: nova kocka
`qnc-settings-window` (vlastiti prozor bloka Postavki na sredini ekrana, vlastita traka i editor izgleda, fiksna velicina,
izbornik lijevo, panel desno, mreza polja Postavki; mjere `LOOK_KEYS`); export predlosci je koriste (njihov prozor vise nema
vlastitu kopiju). Nova kocka `qnc-ai-settings-view` (+ izgled `contracts/ui/forms/ai-settings.look.json`): u formi jedan redak,
u prozoru lijevo vlastiti i gotovi AI predlosci (`qnc-ai-features`: naziv, AI mogucnosti s ovisnostima, Spremi kao vlastiti,
Obrisi vlastiti), ispod crte AI motori, AI server i LLM (`qnc-ai-server-view` `panel`, mreza), zajednicka AI mapa
(`qnc-ai-catalog` `set_share`), oznake kadrova. Blokovi `ai_share` i `ai_server` iz forme Postavke zamijenjeni blokom `ai`.
Datoteke su iste kao prije (dijeli ih klasicni QNC). AI motori i oznake kadrova: korak 2 i 3. Uzivo nije provjereno.
Izvedeno 2026-11-23 (AI postavke, korak 2 od 3: AI motori): nova kocka `qnc-ai-catalog-edit` (AI katalog racunala kao JSON,
polja koja ne zna ostaju): koji motor je najbolji, brzi i prijepis dok svira, niti i klipova odjednom svakog motora, model
svakog drugog AI posla (vremena slova, sadrzaj kadra, opis kadra, prijevod, Smooth) iz modela zajednicke AI mape, na cemu
radi opis kadra, slika po kadru. Spremi ne zapisuje promjenu koja bi pokvarila motor koji je radio (iste provjere kao AI
kocke pri pokretanju); sto vec nije radilo ne smeta. U prozoru AI postavki lijevo "AI motori". Usput: savjet zajednicke AI
mape imao je `\` bez escapea, pa se rjecnik QNC-AI-ja nije ucitavao (od koraka 1). Uzivo nije provjereno.
Izvedeno 2026-11-23 (AI postavke, korak 3 od 3: oznake kadrova): nova kocka `qnc-shot-labels-edit` (popis oznaka racunala
kao JSON, polja koja ne zna ostaju): naziv, upit modelu, izjava da/ne, nova oznaka (sifra iz naziva, nikad dvaput), brisanje
(s njezinim pravilima), pragovi `least` i `statement_least`, pravila opisa kadra (oznaka i rijeci). Spremi zapisuje samo popis
koji `qnc_shot_labels::Labels::read` cita. Nova oznaka nema kljuc rjecnika: naziv se pise kako je upisan. U prozoru AI
postavki lijevo "Oznake kadrova". AI postavke imaju sve sto je trazeno (predlosci, motori, server i LLM, AI mapa, oznake).
Uzivo nije provjereno.
Popravak 2026-11-23 (korisnik: "u desnom panelu za Oznake trebas dodati vertikal scroll"): prozor bloka Postavki (`qnc-settings-window`) ima okomiti scroll i u izborniku i u desnom panelu, za svaki prozor takvog bloka (export, AI postavke). Uzivo nije provjereno.
Ispravak 2026-11-23 (korisnik: "ne pragovi, samo OZNAKE trebaju scroll bar"): desni panel prozora bloka vise ne skrola cijeli; u oznakama kadrova skrola samo popis oznaka, pragovi, nova oznaka, pravila i Spremi ostaju na mjestu. Izbornik lijevo skrola kad je visi od prozora. Uzivo nije provjereno.
Ispravak 2026-11-23 (korisnik: "pravila opisa trebaju scroll; desni panel isto poravnanje, isti razmak izmedju redova i isti font; potrazi kocku stila i sve radi po njoj"): oznake kadrova crtaju se kockom stila Postavki (`qnc-settings-form`: naziv iznad polja, mreza prozora): pragovi, svaka oznaka (naziv je naziv polja, polje je upit, uz polje Izjava i X), nova oznaka, pravila (Oznaka i Rijeci opisa, X). Popis oznaka i popis pravila skrolaju svaki zasebno. Uzivo nije provjereno.
Ispravak 2026-11-23 (korisnik: "i dalje ne postujes stil"): oznake kadrova crtaju se retcima Postavki (`qnc_settings_rows::inline_row`: naziv lijevo, polje, stupac gumba), kao glavna forma Postavki; pragovi kao broj s tri decimale (prije 0.15000000596); pravilo je "Pravilo n" s izborom oznake i rijecima u polju. Uzivo nije provjereno.
Uskladivanje GUI-ja 2026-11-23 (korisnik: "analiziraj GUI kompletne aplikacije i uskladi"). Nalaz: prozori blokova Postavki
(export predlosci, AI postavke, AI server) crtali su naziv iznad polja (`qnc_settings_form::field_grid`), a glavna forma
Postavki ima redak s nazivom lijevo, poljem i stupcem gumba (`qnc_settings_rows::inline_row`); nekoliko mjesta koristilo je
gole egui widgete mimo gui-kita. Izvedeno: `qnc-settings-block::rows` (polja kao retci Postavki: tekst, broj, izbor, trajanje
m:ss; upisano ostaje dok se tipka) koriste export predlosci (i prekidaci kao retci), AI predlosci (naziv, svaka AI mogucnost
kao redak s kucicom i sto treba), AI motori, AI mapa; AI server je retcima s tokenom skrivenim; svi Spremi/Obrisi u stupcu
gumba (`trailing_actions`). Gui-kit (`qnc-ui-kit`) umjesto golih widgeta: pretraga baza, polja putanje i predloska u
Postavkama, gumb "_" prozora rada, gumbi pitanja (`qnc-ai-ask`). Ostaje kako jest: napredne postavke projekta (mreza iz
ugovora forme Projekt), gumb X predloska u popisu Projekta, uredivac izgleda (`qnc-form-look`, alat). Debug build obrisan
(disk pun, 18,6 GiB). Tray nije ponovno izgraden (radi). Uzivo nije provjereno.
Ispravak 2026-11-23 (korisnik: "ne moze svaka forma biti razlicitog stila; pronadji kocku stila ostatka QNC-AI i primjeni na sve"): kocka stila ostatka QNC-AI je `qnc_desktop_theme::apply_settings_look` i mjere forme Postavke (`PanelMetrics` iz ugovora). Prozor bloka (`qnc-settings-window`) vise ne uzima velicinu slova ni razmake iz svog izgleda: koristi te iste mjere i izgled teme; vlastiti izgled prozora ima samo velicinu prozora, sirine izbornika i panela i marginu (`label_size`, `min_cell_width`, `gap`, `cell_height` uklonjeni iz izgleda export predlozaka i AI postavki). Uzivo nije provjereno.
Izvedeno 2026-11-23 (korisnik: "gradi kocku, ne krpaj izgled"): kocka stila postavki je `qnc-settings-block` (`Pen`: mjere
forme Postavke iz ugovora, tema i sirina). Kroz nju i ni kroz sto drugo crtaju svi blokovi Postavki i svi njihovi prozori:
naslov bloka i savjet, sekcija, poruka, redak (naziv lijevo, polje, stupac gumba) s kontrolama retka (`Row`: polje, skriveno
polje, izbornik fiksne sirine koji reze dugi tekst, kucica; sve visine kontrole teme, tekst u ravnini s nazivom), cijeli
redak polja/izbornika/kucice, red kucica u stupcu polja, gumbi ispod stupca gumba, popis redaka koji skrola po cijelim
retcima, polja iz specifikacije, polje vise redaka, izbornik prozora (naslov skupine, stavka, crta). Prebaceni: AI server,
citaci kartica, tray, orkestrator Ingesta, AI postavke (predlosci, motori, mapa, oznake kadrova), export predlosci, lokacije
i vlastiti predlozak forme Postavke. Prozor bloka (`qnc-settings-window`) daje tijelu `Pen` za svaku stranu. Blokovi vise
nemaju svojih mjera ni widgeta (uklonjene ovisnosti na `qnc-desktop-theme`, `qnc-settings-rows`, `qnc-ui-kit`). Napredne
postavke projekta i dalje crta svoja mreza iz ugovora forme Projekt. Uzivo nije provjereno.
Izvedeno 2026-11-23 (korisnik: "prebaci i napredne postavke projekta na kocku"): Napredne postavke projekta (`qnc-project-blocks` `project_advanced`) crtaju se kockom stila postavki (`qnc_settings_block::Pen`): sekcije, polja iz ugovora kao retci, izbor tipkovnice, izvozni preset, spremanje vlastitog preseta (redak s poljem i gumbom), jezik sucelja (isti zapis kao dijeljena kocka `qnc-language-choice`, u retku kocke). Mreza polja iz ugovora (`advanced.grid`) se vise ne koristi za crtanje. Izbor aplikacija ostaje prikaz u stupcima (`qnc-ui-kit` option columns). Uzivo nije provjereno.
Ispravak 2026-11-24 (korisnik: "ako Pragovi imaju poravnanje lijevo, zasto sve nema takvo poravnanje"): redak kocke stila (`Pen::row`) crta sam svoje stupce: naziv pocinje gdje i naslov sekcije, poravnat lijevo i okomito u sredini retka (prije centriran i pomaknut za unutarnji razmak `inline_row`); polje i stupac gumba isti; gumbi ispod retka i polje vise redaka u istim stupcima. Vrijedi za sve postavke. Uzivo nije provjereno.
Ispravak 2026-11-24 (korisnik: "naslov grupe lijevo poravnanje, dijelovi te grupe uvlaka jedan tab; i tako sve"): u kocki stila (`Pen`) naslov grupe i naslov skupine izbornika stoje lijevo; sve sto je u grupi (retci, savjeti, poruke, kucice, polje vise redaka, stavke izbornika) je uvuceno jedan tab (`Pen::tab`, dva unutarnja razmaka forme Postavke). Stavke izbornika lijevo poravnate (prije centrirane). Stupci retka (naziv, polje, gumbi) uvijek tocno svoje sirine, pa gumbi ispod retka stoje u stupcu gumba (prije su Dodaj pravilo i Spremi bjezali na polje). Uzivo nije provjereno.
Izvedeno 2026-11-24 (korisnik: "formu postavke podijeli na kocke ovisno o grupama; to smo vec poceli raditi, a ti si se vratio na monolit"), korak 1: AI postavke su kocke po grupama, svaka drzi svoj nacrt, cita i pise svoju datoteku i crta kockom stila: `qnc-ai-templates-view` (AI predlosci, izbornik i panel, 156 redaka), `qnc-ai-engines-view` (AI motori, 251), `qnc-shot-labels-view` (oznake kadrova, 177), `qnc-ai-share-view` (AI mapa, 45), `qnc-ai-server-view` (vec bio). `qnc-ai-settings-view` je samo prozor, izbornik i slaganje grupa (101 redak, prije 589). Uzivo nije provjereno.
Izvedeno 2026-11-24, korak 2: forma Postavke (i Projekt, ista ploca) slaze grupe iz kocki: `qnc-project-texts` (tekstovi formi i ugovor naprednih postavki, podaci), `qnc-locations-view` (lokacije s preglednikom, 68 redaka), `qnc-project-templates-view` (izbor predloska, Novi projekt, akcije predloska, vlastiti predlozak, 126), `qnc-project-advanced-view` (napredne postavke, 202). `qnc-project-blocks` je slaganje ploce, popisa projekata i redoslijeda grupa (952 redaka svi moduli, prije 1518). Uklonjene ovisnosti forme koje vise ne koristi. Kocka stila dobila `Pen::heading` (naslov grupe kako je napisan). Uzivo nije provjereno.
Izvedeno 2026-11-24 (korisnik: "je li postavke monolit" - "da, kreni"): forma Postavke vise nije ploca forme Projekt. Nova kocka `qnc-settings-board`: lijevo izbornik grupa po ugovoru `contracts/ui/settings.layout.json` (Lokacije, Orkestratori Ingesta, AI, Citaci kartica, Tray, Export), desno samo izabrana grupa, svaka grupa svoja kocka, crta kockom stila. Predlozak projekta i napredne postavke izasli su iz Postavki i ostaju samo u formi Projekt (`templates` uklonjen iz ugovora Postavki). Iz `qnc-project-blocks` uklonjeni `show_settings`, `SettingsBlock`, slaganje blokova Postavki i njihove ovisnosti. Program Postavki (`qnc-project-desktop` settings_only) crta ploci Postavki. Uzivo nije provjereno.
Izvedeno 2026-11-24 (korisnik: "postupno iz QNC-Shared trebamo seliti u QNC-AI... sada bi radio samo QNC-AI izvan Shared foldera"; "da, A, kreni"): QNC-AI vise ne uzima kocke iz QNC-shared. Svih 254 zajednicke kocke (sve osim `qnc-editorial-layout`, koju QNC-AI ne koristi: ime je u QNC-AI preusmjereno na `qnc-ai-editorial-layout`) kopirane su iz QNC-shared (stanje 97f1704) u `crates/`, a `Cargo.toml` korijena pokazuje na `crates/...`; nijedna putanja vise ne vodi u `../QNC-shared`. Vanjske ovisnosti workspacea bile su iste. Ugovori koje te kocke ugraduju a QNC-AI ih nije imao kopirani su u `contracts/` (`modules/done-count.module.json`, `ui/ai-editorial.layout.json`, `ui/ai-shell.layout.json`); ostali razliciti ugovori i katalozi ostaju verzija QNC-AI-ja (`catalogs/ai/catalog.json`, `pack.json`, `ui/editorial.layout.json`, `ui/shell.layout.json`, `seed/system_seed.json`; tipke iste po sadrzaju, drugi redoslijed). `done-count.module.json` `state_policy` je `session_local` (brojac u procesu; `process_memory_only` conformance ne dopusta). Testni primjerci Sony XML-a citaju se iz `crates/qnc-sony-metadata`. QNC i QNC-shared nisu dirani. Od sada se kocke QNC-AI-ja mijenjaju samo ovdje. Provjereno: `cargo check --workspace --all-targets`, testovi kocki koje ugraduju ugovore i kataloge (release), conformance isti kao prije selidbe (18 gresaka, sve od prije). Test `qnc-ingest-select` `failed_probe_is_durable_and_never_retried` pada od 18. 11. (pravilo ponovnog probea u zajednickoj kocki), nije od selidbe.
Izvedeno 2026-11-24 (korisnik: "racunalo moze imati vise korisnika s razlicitim preferencijama"; "preset tipki je po korisniku, jezik po korisniku"): postavke po korisniku. Nova kocka `crates/qnc-user-settings` (+ ugovor `contracts/modules/user-settings.module.json`): mapa korisnika `data/users/<korisnik>/` uz postavke racunala; korisnika daje OS (`USERNAME`, inace `USER`), nikad izmisljen. Postavka se cita iz mape korisnika, a kad je korisnik nema iz `data/<datoteka>` racunala (sto je racunalo izabralo prije i dalje vrijedi); pise se samo u mapu korisnika. Po korisniku su: jezik sucelja (`qnc-ui-text` `chosen_language`, `choose_language`, `Texts::for_host`; `ui-language.json`), smjer kotacica (`qnc-edit-step`, `mouse-wheel.json`), mikrofon OFF-a (`qnc-voice-record` `input_setting`, `voice-input.json`) i preset tipki (`qnc-key-preset` `user_preset`, `choose_preset`, `keyboard-preset.json` `{"preset": ...}`; bez izbora korisnika vrijedi preset aktivnog projekta kao dosad). Testovi kocki, conformance isti (18). Izbor u sucelju dolazi s tabom User u Postavkama (sljedeci korak).
Izvedeno 2026-11-24 (korisnik: "postavke su postavke, ne moze biti vise postavki.. mozes uvesti tabove General, User, Project"): forma Postavke ima tabove na vrhu (kocka stila `Pen::tabs`), ispod lijevo grupe izabranog taba, desno izabrana grupa. Ugovor `contracts/ui/settings.layout.json` (schema 2) nabraja tabove i grupe; grupa smije biti samo u svom tabu (`qnc-settings-board` `Group::tab`, test). Opcenito: Lokacije, Orkestratori Ingesta, AI, Citaci kartica, Tray, Export (postavke racunala). Korisnik: nova kocka `qnc-user-settings-view` - jezik sucelja, preset tipki, smjer kotacica, mikrofon za OFF (s popisom ulaza i Osvjezi; `qnc-voice-record` `input_devices`, `chosen_input`, `choose_input`), sve u mapi korisnika. Projekt: predlosci projekta i njihove napredne postavke istim kockama kao forma Projekt (`qnc_project_blocks::show_templates`, bez Novog projekta). Slaganje Postavki je u ploci (`qnc_settings_board::show_settings`); forma `qnc-project-desktop` samo je poziva (144 redaka, prije 145). Napredne postavke i jezik/preset tipki u formi Projekt jos nisu uklonjeni (sljedeci korak). Testovi, conformance isti (18). Uzivo nije provjereno.
Izvedeno 2026-11-24 (isti zahtjev, zadnji korak): forma Projekt ima samo izbor predloska i Novi projekt (i obrazac priloga otvorenog projekta); napredne postavke predloska, AI predloska, akcije predloska i lokacije su samo u Postavkama (lokacije u tabu Opcenito, predlosci u tabu Projekt; `qnc-project-blocks` `templates` dalje od izbora samo kad crta Postavke). Iz naprednih postavki uklonjeni su jezik sucelja i preset tipki (sekcije `ui_language` i `keyboard_preset` iz `contracts/ui/project.layout.json`, `AdvancedDraft` bez `keyboard_*`): oni su korisnikovi, tab Korisnik. Uklonjena kocka `qnc-language-choice` (bez korisnika; QNC ima svoju). Slot `Locations` uklonjen iz `pts_slots`. Novi projekt dobiva postavke izabranog predloska kakve jesu; tko zeli drukcije, u Postavkama pravi vlastiti predlozak. Conformance isti (18), C2 baseline `settings.rs` 7 -> 6. Uzivo nije provjereno.
Izvedeno 2026-11-24 (korisnik: "u tray dodaj Postavke link"): izbornik traya ima stavku Postavke (`qnc-tray-menu` `Item::Settings`, kod `settings`, prije Administracije), koja otvara program Postavki uz tray (`qnc_ai_open::open`, zapis `settings opened` u logu; greska je poruka traya). Od c9d9035 Postavke su bile samo u formi Administracija. Stavka se moze sakriti u Postavkama (Tray) kao ostale. Ponovno izgradeni svi QNC-AI programi (Administracija je bila gradnja od 22. 11.). Log: tray je u 12:17 dvaput otvorio Administraciju, gumba Postavki u njoj nije bilo; program Postavki sam se pokrece i ostaje otvoren.
Popravak 2026-11-24 (korisnik: Postavke iz traya "ne otvara, ili ce otvoriti, ali to je neprihvatljivo sporo"; log: tray nakon pokretanja 64 s ne radi nista, klik na Postavke izvrsi tek tada; 23. 11. 21 s, prije 0 s): tray svake 2 s, u niti izbornika, cita mrezni citac kartica (`\192.168.100.28\kartice`, Jetson), a dok Jetson ne odgovara svako citanje ceka mrezni timeout (izmjereno 7,6 s po citanju; i `qnc_source_bindings::load` ga cita). `qnc-card-readers` `cards`: svaki citac cita svoja nit svake 2 s (`READ_EVERY`), poziv odmah daje zadnje sto je nasao, novi citac dobiva do 300 ms (`FIRST_WAIT`); nikad ne ceka mrezu. Test s nedostupnom adresom (TEST-NET-1) i mapom s karticom. Vrijedi za tray, Ingest i sve koji citaju izvore. Uzivo nije provjereno.
Izvedeno 2026-11-24 (korisnik: "dodaj jos AI tab i Export tab i u njih premjesti sadrzaj tih tabova"): Postavke imaju tabove Opcenito, Korisnik, Projekt, AI, Export. AI i Export vise nisu zasebni prozori otvarani iz Postavki nego tabovi: lijevi izbornik taba je izbornik grupe (`qnc-ai-settings-view` `menu`/`panel`: AI predlosci, motori, server i LLM, AI mapa, oznake kadrova; `qnc-export-templates-view` `menu`/`panel`: predlosci exporta, gotove postavke, Export XML), desno izabrano (`qnc-settings-board` `Group::own_menu`). Opcenito: Lokacije, Orkestratori Ingesta, Citaci kartica, Tray. Uklonjeni kocka `qnc-settings-window` i look datoteke `ai-settings`, `export-templates` (bez korisnika). Conformance 18 -> 16 (uklonjene nevaljane look datoteke). Uzivo nije provjereno.
Izvedeno 2026-11-24 (korisnik: "1, svaki korisnik svoje predloske"): vlastiti predlosci projekta su po korisniku. `qnc-project-store`: predlozak koji korisnik napravi dobiva vlasnika (`project_templates.created_by` = korisnik kojeg daje OS, `qnc-user-settings`; id `tpl_user_<korisnik>_<naziv>_<ms>`); korisnik vidi, bira, koristi za novi projekt i brise samo sistemske predloske i svoje (`visible`), a izabrani predlozak pamti se po korisniku (`selected_template_id:<korisnik>`). Vlastiti predlosci napravljeni prije (bez vlasnika) vide se svima, bez migracije. Pravilo u ugovoru `project-registry.database.json` (`template_owner_rule`). Test `a_user_sees_and_uses_only_their_own_templates_and_the_system_ones`; 44 testa spremista, conformance isti (16). Uzivo nije provjereno.
Izvedeno 2026-11-24 (korisnik: "u projektu AI postavke trebaju imati samo izbor AI templatea, ne prikaz pojedinacnih dijelova... to imamo u AI tabu"): AI predloska projekta (tab Projekt, napredne postavke) je jedan red izbora AI predloska (`qnc-ai-features-view` `show`, kockom stila); pojedinacne AI mogucnosti, spremanje i brisanje AI predloska samo su u tabu AI (`qnc-ai-templates-view`). Prekidac filmstripa (`ai_switches`) ostaje u istoj sekciji. Conformance isti (16). Uzivo nije provjereno.
Izvedeno 2026-11-24 (korisnik o zajednickoj AI mapi: "ako treba tome je mjesto onda u tabu Opcenito jer to je opci podatak"): Zajednicka AI mapa (gdje su AI modeli, `C:\Users\Public\QNC-AI-share`, i za klasicni QNC) je grupa taba Opcenito (`qnc-settings-board` `Group::AiShare`, `qnc-ai-share-view`), vise nije u tabu AI. Mapa kocki `QNC-shared` nije ista mapa (QNC-AI je vise ne koristi). Conformance isti (16). Uzivo nije provjereno.
Izvedeno 2026-11-24 (korisnik: "Lokaciju IngestBase izdvoji iz Lokacija i dodaj u Zajednicku AI mapu koju ces preimenovati Sustav"): tab Opcenito ima grupu Sustav (`qnc-settings-board` `Group::System`): Zajednicka AI mapa i mapa Ingest baza, oba kao red lokacije s putem, Odaberi i preglednikom (`qnc_locations_view::show_targets`). Lokacije su mapa projekata i mapa exporta. Uklonjena kocka `qnc-ai-share-view` (bez korisnika; AI mapu pise sesija kroz `qnc_ai_catalog::set_share`). Conformance isti (16). Uzivo nije provjereno.
Popravak 2026-11-24 (korisnik: "pokrece se pogresni QNC-ingest wizard kad ubacim karticu"; "izvor ... mora uzimati iz postavki koje su odabrane u trayu"; "Jetson mora raditi preko serijskog broja"): log: prozor Ingesta za karticu G: dvaput u sekundi trazi izvor i dobiva "Izvor nije spojen"; Select je odbio cijelu konfiguraciju izvora ("source serial_number missing") jer je mapa mreznog citaca Jetson bez kartice (Jetson ne odgovara) dodana kao izvor bez serijskog broja (od 22. 11., 2e72306). `qnc-source-bindings` `load`: izvori idu po postavci traja (`qnc_tray_mode`): Local - samo diskovi i citaci ovog racunala; Net ili neizabrano - i mrezni citaci i njihove kartice, svaka po serijskom broju volumena (kao do sada). Pokusaj da izvor bez serijskog broja bude dopusten vracen je na zahtjev korisnika. Kopiranje kocki iz QNC-shared (16b4669) nije prepisalo nijednu kocku QNC-AI-ja (nijedna mapa nije postojala u oba repoa). Test `failed_probe_is_durable_and_never_retried` pada od 18. 11. kao i prije. Uzivo nije provjereno.
Popravak 2026-11-24 (korisnik: "nema ni AI prijepis ni ostale"; snimka: prozor Ingesta za karticu bez AI koraka): baza za karticu uzima izabrani predlozak, a izbor predloska po korisniku (6a7a4b8) nije vidio izbor racunala (`selected_template_id`, predlozak s AI-jem), pa je uzet i kao izbor korisnika upisan prvi predlozak (`tpl_breaking_news`, bez AI-ja). `qnc-project-store` `chosen_template_id`: izbor korisnika, inace izbor racunala, inace prvi vidljivi; upisuje se samo izbor korisnika, nikad zamjenski (test). Pogresno upisani izbor korisnika obrisan primjerom `examples/template_choice.rs --forget-mine` (prije: korisnik `tpl_breaking_news`, racunalo `tpl_user_ingest_all_1794487771065`; poslije se koristi izbor racunala). Baza kartice napravljena u 13:57 ostaje bez AI-ja (postavke pokrenutog projekta se ne mijenjaju). Uzivo nije provjereno.
Izvedeno 2026-11-24 (korisnik: "u Skriptu ne treba obrazac za potpise jer potpisi se kreiraju prilikom kreiranja izjava, njih forma treba citati iz baze"; "neka blok zapamti iz koje je izjave nastao"): blok scenarija pamti izjavu poola (`virtual_shots`) iz koje je nastao. `qnc-script-db`: `Block.statement_id`, stupac `script_blocks.statement_id` (starijoj tablici se dodaje, blokovi ostaju bez izjave), u pogledu `public_script_blocks`. `qnc-script`: izjave se citaju uz scenarij u pozadini (`qnc_virtual_shots::list_shorts`; neuspjelo citanje ide u log, scenarij se cita); novi blok klipa (+ IZJAVA, slozena izjava, izjava prijepisa) dobiva izjavu istog klipa s istim IN/OUT, inace onu koju najvise preklapa (`statement_of`); redak bloka dobiva potpis izjave (`BlockRow.caption`) i polja potpisa (`caption_name`, `caption_role`) iz nje, pa ih izvoz scenarija ima (`with_statements`, `CAPTION_FIELDS`). Panel scenarija (MA Audio, MA Script) polja potpisa vise ne uredjuje: blok klipa pokazuje "Potpis: ime, uloga" iz izjave, "jos bez potpisa" ili "nije nastao iz izjave". Profili scenarija nisu mijenjani (polja potpisa ostaju za izvoz). Blokovi napravljeni prije nemaju izjavu. Testovi `qnc-script-db`, `qnc-script`, conformance (16 kao prije). Uzivo nije provjereno.
Popravak 2026-11-24 (korisnik: "zbrljao si slozenu izjavu, analiziraj"; "da, kreni tim redom"; analiza loga i kopije baze: Azuriraj dok je otvorena slozena izjava prepisao je IN/OUT cijele izjave IN/OUT-om dodanog dijela (shot_002 7541-7929 -> 8221-8533), a + IZJAVA u Scenariju uzela je samo jedan raspon i izjavu pogadala po preklapanju), koraci 1 i 2: (1) Izjava izabrana u poolu (AI Media Assist, prozor medija MA Scripta) ide u Scenarij cijela dok je player pokazuje: + IZJAVA pravi blok od njezina IN/OUT i svih dijelova sa spojevima (Smooth: zadano 8 slika, `qnc-subsegment-edit` `SMOOTH_DEFAULT` je javan; Blic zasad rez) i pamti njezin id (`qnc-script` `chosen_statement_block`, `chose_statement`; `qnc-side-pieces` i `qnc-panel-focus` `chose_statement(.., shot_id)` je predaju, izbor klipa je brise). Bez izabrane izjave blok iz IN/OUT-a pamti izjavu samo kad ima tocno isti klip i IN/OUT (`statement_of`; vise nikad po preklapanju). Blok cija je izjava obrisana pise "izjava iz koje je nastao je obrisana". (2) Azuriraj i fino podesavanje izjave na source timelineu vrijede samo za izjavu jednog raspona (`qnc-virtual-short-cards` `chosen_single`); kod slozene izjave Azuriraj je siv (ona se uredjuje na svom timelineu), a dodavanje dijela ostaje. Testovi `qnc-script`, `qnc-virtual-short-cards` (novi), conformance (16 kao prije). Uzivo nije provjereno.
Popravak 2026-11-24 (isti audit, koraci 3 i 4): (3) Klik na rijec prijepisa dok player svira slozenu izjavu slao je sliku klipa na os izjave i player ga je odbijao ("cue is outside execution range"); sada slika klipa ide na mjesto u izjavi gdje se ta rijec cuje (dio prikazanog klipa prvi, `qnc-side-pieces` `axis_frame`, test), a rijec koju izjava ne kaze ne mice playhead. (4) Otvaranje slozene izjave brise IN/OUT source timelinea ispod nje (`qnc-panel-focus` `open_statement(.., timeline)`): ostajali su IN/OUT prethodno otvorene izjave (1954-10194), koje su onda uzimali Dodaj dio i oznaka rijeci u prijepisu; slozena izjava ne povecava source timeline (`shown_marks` kroz `chosen_single`). Conformance 16 kao prije. Uzivo nije provjereno.
Popravak 2026-11-24 (isti audit, korak 5: blok scenarija Mironik 2676 "ne ne mozemo mozemo ..."): prijepis klipa u bazi imao je u vise redaka svaku rijec dvaput, jednom s vremenom Parakeeta (njegov zapis) i jednom s vremenom wav2vec2, a te dvije se vremenski preklapaju (korekcija je jednom ostavila neuparene rijeci, a neuparena gruba rijec ostaje u svakoj sljedecoj korekciji). Dvije iste rijeci u isto vrijeme nisu govor (ponovljena rijec pocinje kad prethodna zavrsi): `qnc-transcript-db` `without_echoes` ih uklanja pri citanju prijepisa (`read_clip`) i prije i poslije korekcije (`qnc-transcribe-run` `corrected_by_fine`); ostaje prva, s grubim zapisom. Test. Ostaje: poneka rijec koju dva modela cuju razlicito ("neminovno neminovano"); tekst bloka 3 vec je spremljen udvostrucen (blok treba dodati ponovno). Pravi uzrok prvog neuparivanja nije nadjen. Uzivo nije provjereno.
Izvedeno 2026-11-24 (korisnik, obrasci za pisanje, pregled urednika i lektora i cue sheet za rezije, PDF-ovi; "kad korisnik ide na skript formu, najprije se otvori overlay obrazac za naziv, novinar, snimatelj... nakon toga obrazac za pisanje"; "novinar na svom laptopu ne mora automatski upisivati ime"; "vise novinara ucestvuje"; "obrazac zaglavlja u jednom stupcu, prikaz u vise"), korak 1, zaglavlje priloga: novi pripremljeni obrazac priloga `catalogs/story-sheets/tv_prilog.json` (emisija, datum, naslov/slug, trajanje TRT, novinar, montazer, snimatelj, izvor/format, napomene za reziju). Nove vrste polja `qnc-field-spec` `Names` (vise imena, red po imenu, cuva se kao tekst odvojen zarezom) i `Date` (prazan je danasnji); ostali obrasci ih upisuju kao tekst. Nova kocka `crates/qnc-story-header` (+ ugovor): zaglavlje iz obrasca priloga projekta (projekt bez obrasca dobiva TV prilog), citanje i spremanje u bazu projekta izvan niti sucelja (`qnc-newsroom-sheet-db`), nacrt dok se tipka; nijedno ime se ne pogadja. MA Script: pri otvaranju projekta preko forme se otvara obrazac zaglavlja u jednom stupcu (Enter na sljedece polje, na zadnjem otvara pisanje, Esc zatvara bez spremanja, x uklanja ime, prazan red dodaje novo); spremljeno zaglavlje stoji na vrhu forme za pisanje u tri stupca, klik na naslov ga otvara ponovno (`qnc-script-writer-panel` `header.rs`, `qnc-script` ga drzi). Akcije kataloga `story_header_*` bez tipki. Nije izvedeno (sljedeci koraci): korisnicki profil s imenima i ekipom (u Postavkama), forma za pisanje u tri stupca, pregled urednika i lektora, cue sheet za reziju. Testovi `qnc-story-header` (2), conformance (16 kao prije). Uzivo nije provjereno.
Izvedeno 2026-11-24 (isti zahtjev, korak 2; korisnik: "forma za pisanje priloga moze imati vise kolona: centralna za pisanje i izjave, lijeva za podatke i potpise, desna kao opaske za kadrove"): forma za pisanje u MA Scriptu ima tri stupca (`qnc-script-writer-panel`): lijevo podaci i potpisi (CG), u sredini blok s tekstom i izjavama, desno kadrovi i napomene; naslovi stupaca na vrhu. Gdje je polje odlucuje profil scenarija, ne kod: `KindSpec.left` i `right` (putanje polja; profil s nepostojecim poljem se odbija, `script_profile.no_field`). Nova vrsta polja `qnc-field-spec` `Lines` (kadrovi, jedan u retku): kadrovi se broje kroz cijeli prilog (KADAR 1, 2...). Novi pripremljeni profil `catalogs/script-profiles/tv_prilog.json` (najava, IT, OFF s CG tekstom, vrstom grafike, CG ulaz-izlaz, kadrovima i napomenom za ton/reziju; IZJAVA i STAND-UP s potpisom iz izjave, CG ulaz-izlaz (prazno: prvih 6 s), napomenom; odjava) je zadani profil (`DEFAULT_PROFILE`); projekt koji vec ima profil zadrzava ga. `qnc-script-panel` `paint_fields(.., Place, shot_from)`, `paint_block_in`, `block_shots`; MA Audio crta sva polja ispod teksta kao prije. Testovi `qnc-script-profile` (zadani profil), conformance (16 kao prije). Uzivo nije provjereno.
Izvedeno 2026-11-24 (isti zahtjev, korak 3; korisnik: "da, promijeni profil i kreni s pregledom za urednika"): aktivni projekt dobio je profil "TV prilog" (primjer `qnc-script-db/examples/use_profile.rs` prima drugi id profila). Gumb "Na pregled" u MA Scriptu uz tekst, A/V scenarij i MOS pise i `<projekt>_script_review.html` (redakcijski obrazac, pregled urednika i lektora; poveznica u statusu vodi na njega): zaglavlje priloga u dva para po retku s trajanjem, status urednika (na cekanju / odobreno / dorada) i lektora (na cekanju / lektorirano) s mjestom za potvrdu, najava voditelja, tablica slika i potpisi (CG) | tekst za citanje | napomene urednika i lektora (prazno, uz napomene novinara), odjava, upute novinaru. Kadrovi su brojani kroz prilog (KADAR n), potpis izjave je jedan redak "CG (Potpis): ime, uloga". Nova kocka unutar `qnc-script-export` `review.rs` (`review_html`, `Review` na stavci), puni je `qnc-script` (`review_of`: polja koja profil stavlja lijevo su potpisi, desno napomene, polja redova su kadrovi); rijeci su u rjecniku (`review.*`). Testovi `qnc-script-export` (novi), conformance (16 kao prije). Uzivo nije provjereno. Status urednika i lektora zasad je samo na dokumentu.
Izvedeno 2026-11-24 (isti zahtjev, korak 4; korisnik: "rezije se salje kad se prilog zavrsi, uzimaju se stvarni TC podaci i trajanje"): cue sheet za reziju. Nova cista kocka `crates/qnc-cue-sheet` (+ ugovor): iz zavrsene price u Storyju (segmenti redom, trajanja u stopi price, lead-in se broji kao u izvezenoj datoteci), blokova scenarija od kojih je nastala (porijeklo segmenta `script:<blok>:<dio>`; uzastopni segmenti istog bloka su jedan element), izjava i zaglavlja priloga pise HTML: zaglavlje sa stvarnim TRT-om, formatom slike iz projekta (npr. 1920x1080 50p 16:9), tonskim kanalima (CH1 OFF/SYNC, CH2 IT/atmosfera) i stanjem; 1 najava voditelja s trajanjem citanja; 2 IN/OUT za realizatora (prva slika i ton, zadnje rijeci, zadnji kadar, vrijeme izlaza); 3 popis grafika s pravim ulazom-izlazom (CG OFF-a iz polja `cg_time` od pocetka bloka, potpis izjave i stand-upa iz izjave; bez vremena prvih 6 s); 4 rezijski tijek (vrijeme, element, kljucne rijeci IN/OUT, napomena za ton/reziju i "Pustiti CG nn na mm:ss", "POZOR: KRAJ PRILOGA!" na zadnjem); posebne napomene iz zaglavlja. `qnc-program-db` `ProgramSegment.origin` (cita se iz tablice, i za pricu napravljenu prije), S-Story pri slanju u Story zadrzava porijeklo iz scenarija. `tools/qnc-export --cue` pise `<projekt>_<revizija>_cue.html` u mapu exporta; prozor Exporta u Storyju ima red "Cue sheet za reziju" uz XML i Express (`qnc-export-choice` `Kind::Cue`). Segmenti poslani u Story prije ove izmjene nemaju porijeklo iz scenarija (element bez teksta i potpisa) - salju se ponovno. Testovi `qnc-cue-sheet` (novi), `qnc-export-choice`, conformance (16 kao prije). Uzivo nije provjereno.
Izmjena 2026-11-24 (korisnik: "s obzirom da val radimo i u qnc-wizardu paralelno dok traje ingest vise nam ne treba brzi val, dovoljan je jedan prolaz preciznog vala"; snimka: grubi val na source timelineu): val je jedan precizan prolaz. Grubi prolaz (zvuk samo intra slika) uklonjen iz `qnc-wave-worker` (`decode_wave` bez nacina coarse, `mxf_intra_sound_samples` i ovisnost `qnc-mxf-index` uklonjeni). Grubi izgled bio je razlucivost: spremljeni val imao je 1200 tocaka po klipu (na klipu od 4 min jedna tocka na 10 slika). Sada `qnc-wave` `peak_count_for`: 50 tocaka u sekundi (jedna po slici 50p), najmanje 1200, najvise 216000 (72 min; dulji klip ih rasporedi); tocke se spremaju na tisucinku (`stored`), pa sat zvuka u 4 kanala stane u zapis vala. `WAVE_RENDER_VERSION` 4: val verzije 2 i 3 i dalje se prikazuje, a radnik ga jednom napravi ponovno (svi klipovi projekta). Polje `coarse` zapisa ostaje za citanje starih zapisa. Test `a_clip_gets_fifty_peaks_a_second_and_an_hour_fits_a_record`, testovi `qnc-wave`, `qnc-wave-worker`, `qnc-artifact-db`, `qnc-timeline-assets`, `qnc-program-waveform`, conformance (16 kao prije). Uzivo nije provjereno.
Izmjena 2026-11-24 (korisnik, snimka mape baze: "u Ingest-Base dodao si i ono sto pripada projektu, a ne ingestu... ingestu pripada samo ono sto naprave radnici QNC-Ingest-Wizard, sve drugo pripada projektu"; izjave smiju ostati u bazi: "nije velika kolicina podataka, kad se kreira projekt to se kopira i u projekt"; "story nema nikakve veze sa ingestom, to je baza projekta"), korak 1: Ingest baza vise nije cijeli projektni direktorij. `qnc-project-store` `create_ingest_base` (isti put kao `create_project`, registracija i zastita iste) pravi samo `INGEST_BASE_DIRECTORIES`: `original`, `proxy`, `products/thumbnails`, `products/filmstrip`, `products/ai_shots` i `products/virtual_shorts` (slike IN/OUT izjava); bez `exports`, `audio`, `incoming`, `prerender`, `voice`, `virtual_segments`, `b_roll_virtual_clips`. `qnc-ingest-base` `make` je koristi. Iz postojece baze `ingest_sony_ilme-fx6v_2026-11-24_14_06...` uz dozvolu korisnika obrisani su `story-draft-1.db` (S-Story nastao jer su forme radile na bazi) i sedam praznih projektnih mapa (zastita brisanja privremeno skinuta i vracena). Test `an_ingest_base_has_only_the_folders_of_the_wizard_and_its_statements`, testovi `qnc-project-store` (46), `qnc-ingest-base`. Sljedeci koraci: projekt nastaje tek u Scriptu (naziv priloga), zastita baze, Incoming u Postavkama.
Izmjena 2026-11-24 (isti zahtjev, koraci 2-4; korisnik: "u brejking nevs ne pravi se projekt na pocetku, projekt nastaje kada se otvara forma Scripts; naziv priloga postaje naziv projekta"; izjave smiju ostati u bazi i kopiraju se u projekt): (2) Breaking news nakon Wizarda otvara formu na bazi kao i prije; forma koju Wizard otvori vise ne nasljeduje vezu prozora Wizarda za bazu (`qnc-wizard-open`: `QNC_WORK_PROJECT` uklonjen), pa prati aktivni projekt. (3) Potvrda zaglavlja priloga u Scriptu dok je aktivna baza (`qnc-story-header` `keep_story`): projekt se zove po radnom nazivu (`slug`; prazan je poruka `header.slug_needed`), pravi se gdje Postavke drze projekte iz izabranog templatea i uzima bazu (`qnc-ingest-base` `project_of_base`, `take_for_story`), postaje aktivan, zaglavlje ide u njegovu bazu, a prozor ingesta traya (`qnc-ai-open` `open_card_ingest`, vezan uz novi projekt) Selectom uzima bazu kao karticu; pozadinski rad baze ide dalje vezan uz bazu. Nakon toga Script se ne pita zaglavlje ponovno. Nova kocka `crates/qnc-base-statements` (+ ugovor): izjave baza koje je projekt uzeo kopiraju se u projekt kad su njihovi klipovi (po nazivu) uvezeni u projekt, sa slikama IN/OUT iz baze, potpisom i dijelovima; ista izjava se ne kopira dvaput; pokrece je pozadinski radnik nakon svakog uvoza i daje joj popis baza (`copy_base_statements`, zapis `base-statements` u logu; kocka ne ovisi o `qnc-ingest-base`, C6). (4) Zastita: `qnc-db-broker` `is_ingest_base` (ime u `public_project_origin` pocinje s `Ingest `), uz bazu se ne pravi S-Story (`with_companion` odbija `story-draft-n.db`), a `qnc-program-db` i `qnc-script-db` odbijaju svaki upis u bazu porukom `db.ingest_base_project_only`. Prazne tablice price koje modul pri otvaranju napravi i dalje mogu nastati u bazi. Test `an_ingest_base_is_known_by_its_own_name_and_gets_no_draft_story`; testovi `qnc-db-broker`, `qnc-program-db`, `qnc-script-db`, `qnc-story-header`, `qnc-ingest-base`; conformance 16 kao prije (provjera izolacije sada navodi i `qnc-story-header`). Uzivo nije provjereno; `qnc-base-statements` nema test s pravim projektima.
Izmjena 2026-11-24 (isti zahtjev, korak 5a; korisnik: "incoming treba dodati u postavkama i u njima postavke putanje direktorija; incoming ima status inputa, kao virtualna kartica: klipovi poslani preko FTP-a ili Filemaila"; "moze biti i na serveru, a moze biti i u racunalu"; "daj opcije: automatski ingest ili rucni ingest"): Incoming je postavka racunala, ne projekta. Nova kocka `crates/qnc-incoming` (+ ugovor): `data/incoming.qncincoming` (mjesto: racunalo / LAN / intranet, mapa ili adresa, ingest: automatski / rucno); bez zapisa nema Incominga, nista se ne izmislja; mapa racunala mora biti apsolutna. Nova kocka `crates/qnc-incoming-view` (+ ugovor): grupa Incoming u Postavkama (tab Opcenito, prije Traya; `contracts/ui/settings.layout.json`), Spremi i Ukloni, natpisi u rjecniku Wizarda. Mapa `incoming` vise se ne pravi u projektima (`qnc-project-store` `PROJECT_DIRECTORIES`) ni u bazama. Testovi `qnc-incoming`, `qnc-settings-board`, `qnc-wizard-text`, `qnc-project-store` (46), conformance 16 kao prije. Debug cache obrisan uz dozvolu korisnika (12,1 GB, disk je bio pun). Nije izvedeno (5b, 5c): Incoming kao ulaz u pregledniku Ingesta i automatski ingest traya.
Izmjena 2026-11-24 (korak 5b, isti zahtjev): Incoming je izvor kao kartica. `qnc-incoming` `Incoming::source_uri` (`qnc://local/source/incoming` na ovom racunalu, `qnc://lan|intranet/<server>/source/incoming` za dijeljenu mapu servera) i `folder`; lokacija mora biti mapa koju racunalo dohvaca (apsolutna, i `\server\share`). `qnc-source-bindings` `with_incoming` (u `load`, za svaki nacin traya): Incoming je registrirani izvor "Incoming" s probeom lokalnih izvora, pa ga preglednik Ingesta pokazuje pod Racunalo, LAN ili Intranet, a Select, player i radnici ga citaju bez posebnog koda (mapa bez kartice: svaka video datoteka je klip). Testovi `incoming_is_a_source_of_its_place_named_by_its_server`, `incoming_set_on_this_computer_is_a_source_and_unset_is_none`.
Izmjena 2026-11-24 (korak 5c, isti zahtjev): automatski ingest Incominga. Nova kocka `crates/qnc-incoming-watch` (+ ugovor): kad je Incoming postavljen na automatski ingest, tray svakih 5 s u svojoj niti pogleda njegovu mapu (samo citanje: nazivi, velicine, zadnji upis; skrivene i datoteke koje jos stizu `.part`, `.tmp`, `.filepart`, `.crdownload` se preskacu) i kad je sadrzaj drukciji od zadnjeg uzetog i 10 s se ne mijenja, javlja da je spreman. Tray (`open_incoming`) ga ingestira kao mapu (`--folder-uri` izvora Incominga, kroz orkestrator traya) u jednu bazu Incominga ("Ingest Incoming ..."; Select zadrzava klipove koje ima i dodaje nove), u prozoru kao za mapu; dok prozor te baze radi, sljedeci pogled ga uzima ponovno. Zapamceno je samo dok tray radi; nakon pokretanja prvi pogled ingestira jos jednom, sto nista ne uzima dvaput. Test `what_arrived_is_ingested_once_it_stops_changing_and_only_once`; conformance 16 kao prije. Uzivo nije provjereno (tray treba ponovno pokrenuti).
Izmjena 2026-11-25 (kostur zooma, korak 1; korisnik: "najprije cemo odrediti skeleton grafickih dijelova, pa tek onda ostalo"; dogovor u `docs/zoom-skeleton.md`): prozor zooma (`qnc-trim-overlay`) ima gornju traku s nazivom i gumbom × (Zatvori, radnja Esc); prozor se pomice povlacenjem te trake, a polozaj se pamti dok aplikacija radi. Red transporta ima novi gumb Play / Pauza (radnja `play_pause`, Space) uz Odustani, Spremi i Zatvori. Na dnu je statusna traka: lijevo poruka vlasnika zooma, desno mjesto za trazilicu teksta izjave (dolazi u koraku 4). Ponasanje zooma nije mijenjano (playeri, jedno uzeto, Spremi = Enter: koraci 2 i 3). Rjecnik `zoom.title`, `zoom.play`. Testovi `qnc-trim-overlay`, `qnc-ui-text`, conformance 16 kao prije. Uzivo nije provjereno.
Izmjena 2026-11-25 (kostur zooma, korak 2, playeri; `docs/zoom-skeleton.md` [B]): dok je strana uzeta, ta strana postaje player (slika monitora dok strelice i kotacic micu rub), a srednji prozor drzi sliku gdje je rub bio prije pomaka (naziv "Prije"); nakon Spremi (ili kad nista nije uzeto) srednji je opet player cijelog timelinea. Pravilo je jedno, `qnc-program-view` `hand_player` (i novo polje `EditStill.middle`: srednje mjesto nikad nije strana reza; `qnc-trim-overlay` po njemu, ne po `live`, trazi strane i liniju reza). Staro mjesto daju vlasnici: source timeline (izjava) iz pamcenja izvornog panela (`qnc-source-panel` `origin`, `qnc-source-timeline` `mark_origin`, `SourcePick::with_origin`), slozena izjava iz spremljenih dijelova prije nacrta (vlastiti rub dijela). Story/S-Story parovi slika i obican source IN/OUT nemaju srednji player (nije mijenjano; player u Storyju svira spremljenu pricu, ne nacrt). Rjecnik `zoom.before`. Testovi (release profil, debug ne stane na disk) `qnc-program-view` (2 nova), `qnc-trim-overlay`, `qnc-subsegment-edit`, `qnc-program-segments`, `qnc-source-timeline`, `qnc-trim-stills`, `qnc-panel-focus`, `qnc-ui-text`; conformance 16 kao prije. Pada `qnc-source-panel` `undo_puts_only_the_taken_mark_back_where_it_was` i bez ove izmjene (postojeci kvar). Uzivo nije provjereno.
Izmjena 2026-11-25 (kostur zooma, korak 3a; korisnik: "Enter snima, ali ne zatvara prozor"): Spremi je Enter. Radnja `zoom_save` je uklonjena (`qnc-edit-verbs` `Verb::Save`, katalog tipki); gumb Spremi i klik na srednji player salju `activate_focused_item` na panel vlasnika. Enter dok je nesto uzeto sprema, a prozor ostaje otvoren: na panelu Segmenti rub slota i M marker se upisu i ponovno uzmu (`qnc-program-segments` `save_and_keep`, `qnc-panel-focus` route); u slozenoj izjavi rub, rez, ton spoja, ton dijela, slot i slip se upisu i ostaju uzeti (`qnc-subsegment-edit`, Enter prije ostalih tipki); na source timelineu Enter pusta oznaku gdje je (vlasnik je upisuje), a zoom obicnog IN/OUT-a (ne samo izjave) ostaje otvoren na strani koja je bila uzeta dok ga Esc ili Zatvori ne zatvore ili se ne izabere drugi klip. Srednji prozor je player cim je uzeti rub tamo gdje je spremljen (`hand_player`: nepomaknut rub ne mijenja prozore). Jedno uzeto na source timelineu (audit A3; proba 24. 11.): uzimanje A1/A2 pusta uzeti IN/OUT gdje je, a uzimanje IN/OUT-a (i povlacenje) zadrzava nacrt uzete trake, oboje kao Enter (`qnc-source-timeline` `keep_lane`). Pomoc F1 (Enter). Ostale stvari uzete u Storyju (krivulja, zvuk dijela, J/L, slip) Enter i dalje pise i pusta. Testovi (release) `qnc-source-timeline` (novi `a_lane_and_a_mark_are_never_taken_together`), `qnc-program-segments` (novi `a_source_zoom_stays_open_on_its_side_after_enter_until_it_is_closed`), `qnc-program-view`, `qnc-edit-verbs`, `qnc-trim-overlay`, `qnc-subsegment-edit`, `qnc-panel-focus`, `qnc-editorial-application`, `qnc-ingest-application`, `qnc-keyboard-shortcut`, `qnc-key-cheatsheet`, `qnc-timeline`; conformance 16 kao prije. Uzivo nije provjereno.
Izmjena 2026-11-25 (kostur zooma, korak 3b; `docs/zoom-skeleton.md` [C], korisnik: "sredina pomak, kraj rub"): traka slota ispod slike u zoomu ima tri mjesta: lijeva cetvrtina uzima IN tog slota, desna cetvrtina OUT (produljenje ili skracenje tim rubom), sredina uzima cijeli slot za pomak. Krajevi su tamniji, a kursor kaze sto klik radi (sirenje na kraju, pomak u sredini). Pravilo je u `qnc-program-view` (`StillStrip.edges`, `left_click`, `STRIP_END_SHARE`, `SLOT_EDGE`). Story i S-Story: kraj je Ctrl+I / Ctrl+O tog slota (nova naredba `qnc-program-commands` `ZoomSlotEdge`, cilj `slot:<id>`), sredina kao i prije uzima slot; slozena izjava: kraj je rub dijela (`subsegment_take_edge`), sredina uzima dio cijeli kao Ctrl+S (`select_current_marker_slot`; prije je lijevi klik samo birao slot, prvi i zadnji dio se ne pomicu). Testovi (release) `qnc-program-view`, `qnc-program-commands` (novi), `qnc-subsegment-edit` (prilagoden), `qnc-program-segments`, `qnc-trim-overlay`, `qnc-panel-focus`; conformance 16 kao prije. Uzivo nije provjereno.
Izmjena 2026-11-25 (kostur zooma, korak 3c; `docs/zoom-skeleton.md` [D]): Space ili gumb Play / Pauza dok je zoom otvoren i nista ne svira stavlja playhead na pocetak dijela koji zoom pokazuje i pusta do njegova OUT-a, gdje stane na zadnjoj slici; dok svira, Space pauzira kao i uvijek. Dio daje vlasnik u `ZoomSound.play_part` (u slikama onoga sto player pusta): source timeline klip od IN do OUT, Story uzeti slot (cijeli ili rubom), uz uzeti M marker slot iza njega, S-Story klip uzetog ruba u prici, slozena izjava uzeti ili izabrani dio, inace prikazani opseg (slot ili cijela izjava). Play dijela je u kocki `qnc-playhead-moves` (`play_part`, uz shuttle i trim play); `qnc-panel-focus` (`zoom_play_part`) ga pokrece samo kad player pusta os zooma. Testovi (release) `qnc-program-segments` (novi `a_source_zoom_plays_from_in_to_out`), `qnc-subsegment-edit`, `qnc-panel-focus`, `qnc-playhead-moves`, `qnc-program-view`, `qnc-trim-overlay`, `qnc-editorial-application`; conformance 16 kao prije. Uzivo nije provjereno (zaustavljanje na OUT-u treba pravi player).
Izmjena 2026-11-25 (kostur zooma, korak 4; `docs/zoom-skeleton.md` [H]): statusna traka zooma ima desno trazilicu teksta izjave kad prikazani klip ima prijepis (AI Media Assist, MA Script): "Potrazi:", polje i "n od m"; Enter u polju ide na sljedeci nalaz i stavlja playhead na njega (zoom ga prati). Nalazi se broje samo unutar izjave, IN do OUT prikazanog klipa. To je zasebna pretraga prijepisa, uz pretragu panela prijepisa: `qnc-transcript` `zoom_search` (`SearchView.within`, radnje `zoom_search_term`, `zoom_search_next`; Enter u opsegu `transcript_search` kataloga), polje je isto polje panela (`qnc-transcript-panel` `zoom_search_field`, `zoom_search`). Zoom ostaje pasivan: statusna traka daje desnu polovicu polju koje preda pozivatelj (`qnc-trim-overlay` `Search`, `show(.., search)`, `qnc-segment-panel` `trim_zoom(.., search)`); ploca forme preda ga u istom retku (C10 isti), slozena izjava ne preda nista. Testovi (release) `qnc-transcript` (novi `a_search_within_a_statement_finds_only_there`), `qnc-transcript-panel`, `qnc-trim-overlay`, `qnc-segment-panel`, `qnc-keyboard-shortcut`, `qnc-key-cheatsheet`, `qnc-editorial-application`, `qnc-panel-focus`, `qnc-subsegment-panel`; conformance 16 kao prije. Uzivo nije provjereno.
Izmjena 2026-11-25 (korisnik: "Space pleja od trenutne pozicije playheada... najprije to rijesi"; zamjenjuje Space iz koraka 3c kostura zooma): u zoomu Space i Play/Pause pustaju od mjesta gdje playhead stoji, nikad skokom na pocetak dijela (log: svaki Space je slao Cue na IN izjave). Na pocetak dijela vodi samo klik na player u sredini zooma. Playhead unutar dijela koji zoom pokazuje: play staje na njegovu OUT-u; izvan njega obican play. Pravilo je u kocki `qnc-playhead-moves` (`play_part` uzima potvrdjenu sliku playera), ruta samo pita kocku; `qnc-program-view` `ZoomSound.play_part`, `docs/zoom-skeleton.md` [D]. Testovi (release) `qnc-playhead-moves`, `qnc-panel-focus`, `qnc-program-view`, `qnc-program-segments`. Forme izgradjene, osim AI Media Assista (bio je otvoren). Uzivo nije provjereno.
Izmjena 2026-11-25 (korisnik: "ne veži zoom ni za jednu formu, zum mora biti univerzalan"; "zoom je uvećani dio timelinea, i Ingest može imati zoom, ali ga trenutno ne koristimo"; korak 1 od 2: source timeline): zoom IN/OUT-a i izjave je dio kocke source timelinea, ne forme ni kocke price. `qnc-source-timeline` `zoom.rs` (`SourceZoom`): slike (IN/OUT, izjava s playerom u sredini i `hand_player`), zvuk na osi klipa, ostaje otvoren nakon Entera na zadnjoj strani do Esc/Zatvori ili drugog klipa (`close_zoom`), slike i fini val kroz `qnc-trim-stills`; `SourceTimelineView.zoom`. Forma kaze samo koristi li zoom: `sync(.., ZoomUse)` (`On`; `Yield` dok rub segmenta drzi rez; `Off` u Ingestu zasad). Crta ga `qnc-source-timeline-view` `show_with` (trazilica izjave u statusnoj traci kad pozivatelj ima prijepis); Story ploca vise ne predaje trazilicu zoomu price. Zvuk klipa na njegovoj osi je jedna funkcija `qnc-program-view` `ClipAxis` (koristi je i zoom ruba segmenta). Iz `qnc-program-segments` uklonjeni zoom izjave, `statement_zoom`, `source_zoom_side`, `close_statement_zoom`, `SourcePick.statement`/`origin`; ostaje samo zoom ruba segmenta. Play u zoomu source timelinea vodi postojece pravilo source timelinea (`qnc-source-panel` `stop_on_out`: unutar izjave od playheada do OUT-a). Testovi preseljeni (`qnc-source-timeline` zoom, `qnc-program-view` `ClipAxis`), release testovi dotaknutih kocki prolaze, conformance 16 kao prije; forme izgradjene. Uzivo nije provjereno. Korak 2 (Wrap i slozena izjava bez forme) slijedi.
Izmjena 2026-11-25 (isti zahtjev, korak 2): zoom Wrap redova, slota i ruba segmenta (i ruba klipa u S-Storyju) crta sama kocka panela Segmenti (`qnc-segment-panel` `show`, kao upozorenje i prozor exporta), ne ploca forme; ploca Storyja/MA (`qnc-editorial-blocks` `preview`) vise ne crta nijedan zoom. Zoom slozene izjave i dalje crta njezina kocka (`qnc-subsegment-panel`). Testovi (release) `qnc-segment-panel`, `qnc-editorial-blocks`, `qnc-right-panel`, `qnc-panel-focus`; conformance 16 kao prije. Uzivo nije provjereno (korisnik proba).
Izvedeno 2026-11-25 (korisnik: "zumu dodati history bazu s padajućim izbornikom u traci zaglavlja, korisnik se može vratiti na bilo koju poziciju iz history"; "po klipovima se vodi, ne zajedno"; prije C reza): povijest zooma. Nova javna kocka `crates/qnc-edit-history` (+ ugovori `contracts/modules/edit-history.module.json`, `contracts/databases/edit-history.database.json`; modul tablica posrednika, `edit_history` / `public_edit_history`; conformance: na popisu javnih DB vlasnika): zapis po klipu (vrijeme, opis, stanje kako ga je zapisao vlasnik; kocka stanje ne cita), najnovijih 200 po klipu, `ClipHistory` cita u pozadini svake sekunde i pise bez cekanja. Zoom source timelinea (`qnc-source-timeline` `zoom.rs`): Spremi/Enter koji je pomaknuo IN ili OUT upise zapis "IN tc · OUT tc" (prvi zapis klipa je stanje prije prve izmjene); Esc koji vrati staro ne pise nista. Traka zaglavlja zooma ima padajuci izbornik "Povijest (n)" lijevo od ✕ (`qnc-trim-overlay` `paint_history`, model `qnc-program-view` `ZoomHistory`, `SegmentsView.zoom_history`): najnovije gore s vremenom; klik na redak vraca. Tipke: Ctrl+H (`zoom_history_open`, QNC preset, source_timeline i storyboard) otvara i zatvara popis, gore/dolje biraju redak, Enter vraca, Esc zatvara (`SourceTimeline::history_key`, poziva ga i `route_input` i fokus Storyja). Vracanje stavi IN i OUT tog zapisa, uzme stranu koju zoom pokazuje (Enter ga zapise kao svaku izmjenu, i izjavu) i samo je novi zapis "Vraceno: ...". Imena radnji u `qnc-edit-verbs` (`HISTORY_OPEN`, `HISTORY_RESTORE`); tablica tipki zna H. Panel Segmenti i slozena izjava jos nemaju povijest (ista kocka, sljedece). Testovi (release) `qnc-edit-history` (2), `qnc-source-timeline` (vracanje), `qnc-keyboard-shortcut`, `qnc-panel-focus` (zlatne tablice), `qnc-timeline`, `qnc-ui-text`; conformance 16 kao prije. Forme izgradjene. Uzivo nije provjereno.
Izvedeno 2026-11-25 (korisnik: "kvazi git sistem koji pamti sve radnje od pocetka edita do kraja za cijelu aplikaciju"; "projekt je korisnicka kategorija, niko ne moze brisati osim korisnika"; "sve u kockama, kocka obavlja samo jednu radnju"; korak 1 od 4): dnevnik projekta. Svaki upis korisnicke izmjene kroz posrednika baze postaje commit: vrijeme, autor (korisnik@racunalo procesa koji trazi, i preko LAN-a), modul, radnja (`kind` zahtjeva) i retci prije i poslije. Dvije nove kocke: `crates/qnc-change-capture` (+ ugovor; hvata retke koje jedan upis promijeni: TEMP okidaci samo na toj vezi, retci kao JSON u TEMP tablici u istoj transakciji, `install`, `take`; bez SQLite session ekstenzije jer ona trazi bindgen za svaku gradnju) i `crates/qnc-project-journal` (+ ugovor; cuva commitove: `project_journal`, `project_journal_changes`, `public_project_journal` u bazi u koju ide izmjena, projektnoj ili radnoj prici verzije S-Storyja; samo dodaje i cita). `qnc-db-broker`: `TableModuleFactory::journaled` / `OwnedTables::JOURNALED` (tablice cije su izmjene korisnikove), `Request.author`, `local_author` (nova `qnc-workstation-identity::read_user_and_workstation`, bez serijskog broja); zastita modula (`write_only_own_tables`) pusta samo TEMP okidace, njihovu tablicu i dodavanje u dnevnik, shema projekta i izmjena dnevnika ostaju zatvorene (test). Biljeze se: prica (`story_items`, `story_markers`, `story_marker_slots`), scenarij, izjave (`virtual_shots`, `virtual_shot_parts`), zvuk klipa, verzije S-Storyja, obrazac priloga; ne biljeze se Undo i povijesti (to su vec dnevnici), odabir ni ono sto pozadinski radnici sami naprave. Commit ide odmah nakon upisa (pad tocno izmedu njih ostavlja izmjenu bez commita; zapis u log). Nista jos ne cita dnevnik (koraci 2-4: povijest zooma iz dnevnika, Undo price i scenarija, povratak na trenutak samo za korisnika projekta). Testovi (release) `qnc-change-capture` (2), `qnc-project-journal` (1), `qnc-db-broker` (10, novi commit kroz pravi put i zatvorena shema), testovi modula s biljezenjem; conformance 16 kao prije (posrednik i kocke dnevnika na popisu javnih DB pisaca). Forme i radnik izgradjeni (tray je bio pokrenut). Uzivo nije provjereno.
Izvedeno 2026-11-25 (korisnik: "da, nastavi s korakom 2"; dnevnik projekta, korak 2): povijest zooma po klipu cita se iz dnevnika projekta, druge povijesti nema. `qnc-edit-history` (vlastita tablica povijesti) zamijenjen je kockom `crates/qnc-clip-marks` (+ ugovori modula i baze `clip-marks`; conformance popis javnih DB pisaca): tablica `clip_marks` / `public_clip_marks` drzi IN i OUT klipa kakve je zadnji Spremi na source timelineu ostavio (prvi Spremi klipa najprije zapise gdje su bili, pa se pocetak uvijek moze vratiti); tablica je u dnevniku (`JOURNALED`), pa je svaki upis commit s autorom, vremenom, prije i poslije. Povijest klipa (`History`) su ti commitovi (`qnc-project-journal` nova `row_history`: commitovi koji su mijenjali redak tablice s danim kljucem, najstariji prvi, najnovijih 200); povratak na poziciju je upis kao svaki drugi (radnja `back`, u popisu "Natrag na ..."). Source timeline ne uzima oznake iz te tablice (redak je samo ono sto je spremljeno). `zoom.rs` pise `keep`/`back`, red popisa slaze iz IN/OUT zapisa i timecodea klipa. Tablica `edit_history` postojecih projekata ostaje neiskoristena (bez migracije). Rjecnik `db.clip_marks_*` umjesto `db.edit_history_*`. Testovi (release) `qnc-project-journal` (2), `qnc-clip-marks` (2), `qnc-source-timeline` (15), `qnc-db-broker`, `qnc-panel-focus`, `qnc-ui-text`; conformance 16 kao prije. Uzivo nije provjereno.
Izvedeno 2026-11-25 (korisnik: "da, nastavi s korakom 3"; dnevnik projekta, korak 3): Undo i Redo price i scenarija i "undo selected" rade iz dnevnika projekta; snimke cijelih tablica (`story_undo`, `script_undo`) vise se ne pisu (stare tablice ostaju neiskoristene, bez migracije). `qnc-project-journal`: commit ima `undoable` (korak koji Undo komada smije vratiti) i `refers` (commit koji je `undo` vratio ili `redo` ponovio; stupci se dodaju dnevniku prvog dana), `Step`, `stacks` (Undo i Redo komada iz redoslijeda commitova: korak ide na Undo i prazni Redo, `undo` ga seli na Redo, `redo` natrag; snimka i ostalo sto nije korak ne mijenja nista), `commit`. Nova kocka `crates/qnc-journal-revert` (+ ugovor; conformance popis javnih DB pisaca): commit vraca unatrag (`revert`) ili ponovno primjenjuje (`reapply`) na vezi komada, redak po redak po kljucu tablice; redak koji je netko u medjuvremenu promijenio ne prepisuje nego cijeli korak odbija (`journal.changed_since`), a labave stupce komada (odabir, snimka, pecati) ne provjerava i ne vraca; `current`, `put`. `qnc-change-capture` `peek`. `qnc-db-broker`: `OwnedTables::journals` (odabir nije commit, njegovi uhvaceni retci se odbacuju), `undoable`, `journal_step` (korak koji je zadnji upis bio: commit dobiva radnju `undo`/`redo` i `refers`). Prica (`qnc-program-db`): biljezi i `story_state` (labavi su odabir i pecati), Undo/Redo kroz `stacks` i `revert`/`reapply`, dubina Undo/Redo iz dnevnika, "undo selected" trazi zadnji commit price koji je mijenjao objekt (`row_history`) i vraca samo njegov redak, njegova povijest pamti broj commita (stara povijest objekta prije dnevnika se zaboravlja). Scenarij (`qnc-script-db`): korak je svaka izmjena blokova (jedna transakcija, jedan commit), snimka nije korak i Undo je ne dira (labavi stupci glasa). Izmjene prije ovog koraka nemaju oznaku koraka, pa ih Undo ne vraca. Testovi (release) `qnc-project-journal` (3), `qnc-journal-revert` (2), `qnc-program-db` (66; testni pomocnik radi kao posrednik, novi `undo_takes_back_the_edit_not_the_selection_and_never_overwrites_a_change_since`), `qnc-script-db` (26; test #17 o koraku bez stupca zamijenjen testom da snimka nakon izmjene ostaje kad se izmjena vrati), `qnc-db-broker`, ovisne kocke; conformance 16 kao prije. Uzivo nije provjereno.
Izvedeno 2026-11-25 (korisnik: "da, nastavi s korakom 4"; odluke: vlasnik je QNC korisnik koji kreira projekt, povijest je prozor preko forme na Ctrl+Shift+H): povratak cijelog projekta na trenutak dnevnika, samo za vlasnika. `qnc-project-store`: pri kreiranju projekta u bazu projekta (i registar) upisuje se vlasnik (`project_owner` / `public_project_owner`, `qnc_user_settings::user_name`, tj. korisnik prijavljen na racunalo); projekt napravljen prije toga nema vlasnika i vratiti ga smije svatko. `qnc-project-journal`: `Step::Restore` (radnja `restore`, korak koji Undo komada smije vratiti), `after`, `modules_after`, `moments` (vrijeme po lokalnom satu). `qnc-db-broker`: svaka kocka s dnevnikom vraca se na trenutak istim putem (`restore_payload`; `OwnedTables::LOOSE`, `after_restore`): svi njezini commitovi nakon trenutka vraceni u jednoj transakciji (redak promijenjen u medjuvremenu odbija sve), najprije samo proba (`check`). Prica nakon povratka javlja novu reviziju i zaboravlja povijest objekata. Nove kocke (s ugovorima modula): `qnc-project-restore` (vraca sve kocke s commitovima nakon trenutka: najprije proba svih, pa vracanje; svaka kocka jedan commit `restore`), `qnc-project-history` (aktivni projekt nalazi sam iz baze; trenuci newest first, vlasnik, provjera vlasnika, povratak u pozadini; nista se ne brise: povratak je i sam trenutak, trenuci nakon onog na koji se vratilo ostaju u popisu kao grana), `qnc-project-history-view` (prozor: popis, vlasnik, "Vrati projekt na ovaj trenutak", Zatvori; klik osvijetli red, dvoklik vraca). `qnc-form-host` drzi povijest za svaku formu: Ctrl+Shift+H (nova radnja kataloga `project_history_open`, QNC preset, scopeovi `source_timeline` i `storyboard`, grupa pomoci Opcenito) otvara i zatvara prozor, dok je otvoren uzima sve tipke (gore/dolje red, Enter vraca, Esc zatvara); forme i aplikacijski slojevi nisu mijenjani. Povijest radi na bazi projekta; verzije S-Storyja imaju svoje baze i dnevnike i ne vracaju se ovim prozorom. Ingest nema prozor (njegova forma nema temu za pitanja). Testovi (release) `qnc-project-history` (2: vracanje kroz pravi posrednik, povratak je trenutak; tudji vlasnik odbijen), `qnc-project-store` (46, vlasnik zapisan), `qnc-project-journal`, `qnc-db-broker`, `qnc-program-db`, `qnc-script-db`, `qnc-form-host`, `qnc-panel-focus`, `qnc-keyboard-shortcut`, `qnc-ui-text`; conformance 16 kao prije. Uzivo nije provjereno.
Izmjena 2026-11-25 (korisnik: "S-Stori i Stori bi se trebali graditi na isti nacin"; "S-Story dobiva lead-in i lead-out kao Story"; zamjenjuje odluku od 31. 10. "kopija Storyja bez lead-ina i lead-outa"): nalaz u kodu: S-Story je imao pocetni i zavrsni marker kao Story, ali bez lead-ina i lead-outa IN prvog klipa padao je tocno na lijevi rub prvog Wrap reda, a OUT zadnjeg na desni rub zadnjeg, pa se nisu vidjeli; u Storyju stoje unutar reda, iza lead-ina i ispred lead-outa. Sada svaka verzija S-Storyja dobiva lead-in i lead-out iz postavki projekta istim putem kao Story (`qnc-program-db` `sync_leads` bez iznimke za verziju), zalijepljene za prvi i zadnji klip: M markeri S-Storyja su granice dvaju korisnikovih klipova, na granici leada nema markera (`clip_slots` `borders`, `lead_parts`); pocetak i kraj price su zakljucani kao u Storyju (`qnc-program-segments` vise ih ne otkljucava u S-Storyju). Send to Story i dalje salje samo korisnikove klipove (leadovi se ne salju). Postojece verzije dobivaju leadove pri prvom sljedecem upisu. Testovi `qnc-program-db` (67: test verzije prepravljen na novo pravilo, novi `the_markers_of_an_s_story_with_leads_are_the_borders_of_its_clips`), `qnc-program-segments`, `qnc-panel-focus`, `qnc-segment-panel`, `qnc-program-view`, `qnc-editorial-application`; ugovor `skeleton.database.json`; conformance 16 kao prije. Uzivo nije provjereno.
Izmjena 2026-11-27 (korisnik: slozena izjava se nije mogla napraviti nakon klika na klip u poolu; "pogledaj kod u QNC-pro"; "da, probat cemo"): po uzoru na "Slozena izjava" u QNC-pro (MA Script, `qnc-script` `add_subsegment`). Klik na klip u media poolu vise ne pusta izabranu izjavu (zamjenjuje brisanje izbora od 12. 11.): izbor se mijenja klikom na drugu izjavu ili brisanjem izjave, pa se dio slozene izjave dodaje i iz drugog klipa. "Dodaj slozenu izjavu" bez izabrane izjave sprema oznaceni IN/OUT kao novu izjavu (isto sto Dodaj izjavu); ona ostaje izabrana, pa sljedeci pritisak dodaje dio. `qnc-short-save` `can_compound`, `compound_action`; `qnc-editorial-application`.
Izmjena 2026-11-27 (korisnik: "kad kreiram dodaj izjavu, u source timeline pojavi se ta izjava odma, ne mogu birati dalje; kada ponovo kliknem na isti source klip u media poolu, ne otvara se u source timeline; Dodaj slozenu izjavu stalno je prisutan"; zamjenjuje prethodni zapis istog dana o "Dodaj slozenu izjavu" bez izabrane izjave): izabrana izjava (kojoj "Dodaj slozenu izjavu" dodaje dio) i izjava prikazana na source timelineu (prikaz izjave, Update i fino podesavanje) su dvije stvari. Dodaj izjavu novu izjavu izabire, ali je ne prikazuje: source timeline ostaje na klipu. Klik na klip u media poolu otvara klip (bez prikaza izjave) i ne pusta izabranu izjavu. Klik na karticu izjave je izabire i prikazuje. "Dodaj slozenu izjavu" je aktivan samo kad je izjava izabrana i oznaceni IN/OUT nije njezin. `qnc-editorial-application` `shown_shot_id`.
Dopuna 2026-11-27 (korisnik: "Dodaj izjavu upisuje te podatke u bazu, kreira poster i prikazuje ga u panelu Izjave (to se upisuje i u History), neselektira se i tekst iz Prijepis panela i IN/OUT iz timelinea; sada korisnik moze birati nastavak slozene izjave bez ponovnog selektiranja klipa u media poolu, tada je aktivno dugme Dodaj u slozenu izjavu"): kad je izjava (ili dio slozene izjave) spremljena, IN/OUT source timelinea se brise (`qnc-timeline-model` `clear_source_marks`), pa i oznaka teksta u prijepisu. "Dodaj u slozenu izjavu" je aktivan tek kad je izjava izabrana i korisnik je postavio novi IN ili OUT (zadani pocetak i kraj klipa nisu oznaka). Zapis u History je zapis baze kao i dosad.
Dopuna 2026-11-27 (korisnik: "umjesto da resetiras source timeline... dio koji je bio odabran za izjavu samo lagano zasivis (bez IN/OUT markera), a ostatak timelinea je normalan; da korisnik vidi koji je dio iz klipa vec koristio za izjave"): source timeline lagano zasivljuje svaki dio prikazanog klipa koji je vec u nekoj izjavi (vlastiti raspon izjave i svaki dio slozene izjave s tog klipa; B-roll ne), bez oznaka IN/OUT; ostatak timelinea je normalan i IN/OUT se bira kao i prije. Samo prikaz: rasponi iz kartica izjava (`qnc-virtual-short-cards` `used_ranges`), nose ih `qnc-source-timeline` `used`, `qnc-source-dock` `with_used`, crta `qnc-timeline` (`TimelineInput.used`, boja teme `used`).
Pregled 2026-11-29 (korisnik: pregled cijelog repozitorija kao da povijesti razvoja nema; arhitektura i plan stabilizacije, bez pisanja koda): `ARCHITECTURE.md` (ideja, karta sustava i tok podataka, SQLite, katalog finesa koje se ne smiju dirati, razlike izmedu pravila 3a i koda) i `AUDIT_PLAN.md` (8 kriticnih, 35 visokih, 39 srednjih stavki; odluke korisnika u poglavlju D; uzroci poznatih testova koji padaju u poglavlju E; redoslijed u poglavlju F). Citano po podsustavima, nista nije gradeno ni pokretano; kriticne stavke su ponovno procitane u kodu, ostale nose oznaku dokaza. Korisnik je odgovorio na pitanja o namjeri: pravila su upisana u odjeljak 3a ("Odluke korisnika 2026-11-29"), kod jos nije promijenjen. Odjeljak 4 ispravljen. Nijedan popravak iz plana nije izveden.
Popravci 2026-11-29 (korisnik: "ok kreni"; kriticne stavke iz `AUDIT_PLAN.md`, svaka svoj commit): (A-K1) prijepis uzima prozor po prozor i nakon sto je zvuk procitan (`qnc-transcribe-run` `hear_while_read`), pa se dio cuva i kraci klip pusta cijelo vrijeme. (C-K2) fini prolaz ne sprema dijelove i nikome ne ustupa (`qnc-transcribe-queue`): njegov dio je rezao grube rijeci koje ispravlja. (B-K4) kopija baze u pricu ne mijenja nacin baze koja je WAL (`qnc-ingest-base` `copy_tables`). (B-K3) retci koje je uhvatio neuspjeli upis odbacuju se (`qnc-db-broker` `execute`), prije su ulazili u commit sljedeceg upisa. (C-K3) ono sto zoom source timelinea drzi za povijest pripada klipu na kojem je uzeto (`zoom.rs` `held_clip`). (C-K1) "Zaustavi sve, pa Obrisi" brise samo baze ciji uvoz nije gotov; baza kojoj se napredak ne da procitati ostaje (`apps/qnc-ai-tray`, nova ovisnost `qnc-work-progress`). (B-K1) kopija ide u `<projekt>/<original|proxy>/<izvor>/<put na kartici>` (`qnc-ingest-import-worker` `card_path`, `source_folder`; npr. `volume-de666c9f`, za izvor s mreze `lan-<host>-<id>`); vec uvezeni klipovi zadrzavaju svoje adrese. (B-K2, C-V8) nova kocka `crates/qnc-source-identity` (+ ugovor): izvor je volumen provjeren serijskim brojem, a Incoming, mapa mreznog citaca i baza nisu i nemaju sto provjeriti; `qnc-ingest-select` `source_config` pita nju. Provjereno: release testovi `qnc-db-broker`, `qnc-transcribe-run`, `qnc-transcribe-queue`, `qnc-source-timeline`, `qnc-ingest-base`, `qnc-ingest-import-worker` (24, novi `the_copies_of_two_cards_with_the_same_paths_do_not_share_a_file`), `qnc-source-identity` (3 nova), `qnc-source-bindings`, `cargo check` traya, conformance 15 gresaka (prije 16, nijedna nova). Za A-K1, C-K2, B-K4, B-K3, C-K3 i C-K1 nema novog testa. `qnc-ingest-select`: 6 testova pada u ovoj radnoj kopiji, 5 s "format not supported (mxf, h264 yuv422p)" (dekoder nije uz testove nove gradnje) i poznati `failed_probe_is_durable_and_never_retried`; istih 6 pada i s prethodnom verzijom `selection_config.rs`, dakle nisu od ove izmjene. Uzivo nije provjereno.
Popravci 2026-11-29, drugi dio (korisnik: "da", nastavak po `AUDIT_PLAN.md`): (A-V5) ono sto ffmpeg pise na stderr cita se dok radi, na cetiri mjesta: koder jedinice (`qnc-program-render` `encode_picture`), mjerenje zvuka pri spajanju (`qnc-unit-join` `meter`, koji sada i gasi ffmpeg kad citanje padne), posao filmstripa (`qnc-ffmpeg-decode` `run_filmstrip_command`) i optimizirana kopija (`qnc-media-optimize` `wait`); puna cijev vise ne zaustavlja ffmpeg. (A-V9) prijepis uzivo preskace komad koji ne uspije i ide dalje; pet zaredom zavrsava ga za taj klip (`qnc-stream-transcript`). (C-S7) tab exporta za redak bez taba je tab Originala naden po vrsti, ne po mjestu (`qnc-export-choice`). (C-V5) Izlaz iz traya dok se baza brise izlazi tek kad je obrisana. Provjereno: release testovi `qnc-program-render`, `qnc-unit-join`, `qnc-ffmpeg-decode`, `qnc-media-optimize`, `qnc-stream-transcript`, `qnc-export-choice`, `cargo check` traya. Novih testova nema. Uzivo nije provjereno.
Popravci 2026-11-29, treci dio (korisnik: "nastavi"): (C-V9) prerender uzima najam prije citanja price i probe kodera (`tools/qnc-prerender`), a jedinica koja se ponovno pokusava nakon pada vise ne produljuje rad: prerender zavrsi minutu nakon zadnjeg pravog posla (prije se s jedinicom koja odmah pada vrtio bez kraja i svake 2 s citao cijelu pricu). Medukoraci za isprepleteni export (odluka korisnika) nisu izvedeni. (A-V2, prvi dio) cue koji je player odbio ili mu nije uspio vise se ne ceka, a nepotvrden cue se proziva svake milisekunde najvise 2 s (`qnc-player-client` `update_pending_cue`, `PENDING_CUE_FAST`); trajna veza nije izvedena. (A-V13) zatvaranje klijenta playera ceka radnika pola sekunde, zatim ga pusta da zavrsi sam; domacin playera zavrsava kad mu se zatvori stdin. (A-V3) dekoderi pozadinskog punjenja slika otvaraju se na svojoj niti (`open_in_background`), a posao ih ceka (`qnc-broadcast-engine` `backfill.rs` `Pending`), ne nit playera. Provjereno: release testovi `qnc-player-client` (19, novi `a_cue_the_player_refused_is_waited_for_no_more`), `qnc-broadcast-engine` (36), `cargo check` `qnc-prerender`. Uzivo nije provjereno; ovo su izmjene u playeru i traze probu s pravim klipom.
Izmjena 2026-11-29 (korisnik nakon probe: "zadrzao si snimanje u Skriptu iako sam rekao da on ide u MA Audio"): snimanje je izaslo iz MA Scripta. Skripta forme koja ima samo panel za pisanje radi samo s tekstom (`qnc-script` `Script::text_only`, `ScriptView.text_only`; `qnc-side-pieces` je tako slaze za `script_writer_panel`): radnje `record_toggle`, `script_session` i `script_off_recording` nisu njezine, pa ni tipka snimanja ne snima. Iz panela za pisanje (`qnc-script-writer-panel`) uklonjeni gumbi "Citanje cijele price" i "Klip kao snimka OFF-ova", a gumb Snimi na bloku se ne crta (`qnc-script-panel` `block_buttons`). "Citanje cijele price" postojalo je samo u MA Scriptu: sada je u panelu scenarija MA Audija (`qnc-script-panel` `show`), uz gumb Stop, vrijeme i broj citanja dok traje. Popis snimki bloka u MA Scriptu i dalje se vidi i snimka se moze preslusati i izabrati. Karaoke prikaz nije izveden. Provjereno: release testovi `qnc-script` (16), `qnc-script-panel`, `qnc-script-writer-panel`, `qnc-side-pieces` (prosiren test). Uzivo nije provjereno.
Popravak 2026-11-29 (korisnik, slika AI Media Assista bez postera, filmstripa i vala: "pokvario si Media Assist", "krivo si zapisao projekt"; log: radnik projekta 3 sata svake sekunde "posters wanted=118 made=0", stderr radnika 721 MB): projekt napravljen iz zaglavlja u MA Scriptu dobiva kopiju redaka baze kartice (`copy_base_into_story`, od 27. 11.), a ti su retci i dalje imenovali proizvode BAZE (`qnc://local/project/<baza>/products/...` za postere, filmstripove, trake AI kadrova i slike izjava; `qnc://local/db/ingest_content/<baza>/wave/...` za valove), koje projekt ne cita. Uzrok nije u danasnjim popravcima; izasao je na vidjelo jer je danas prvi put projekt napravljen iz baze koja kopira medije. `qnc-ingest-base` nova `bring_products` (poziva je `copy_base_into_story`): mapa `products` baze kopira se u projekt (datoteka koju projekt vec ima ostaje), a u kopiranim tablicama projekta i njegova `ai.db` adrese baze postaju adrese projekta (`readdress`, jedna transakcija po bazi); mediji (`original`, `proxy`) ostaju u bazi, linkani. Postojeci projekt "Nogometni kamp" popravljen primjerom `examples/bring_products.rs` (1965 datoteka, 2480 vrijednosti; prije toga kopija njegovih baza). Primjeri samo za citanje: `qnc-ingest-base/examples/addresses.rs`, `qnc-ingest-select/examples/clip_sources.rs`. Kopirane izjave i dalje nisu commit dnevnika (B-V4). Test `a_story_gets_the_products_of_its_base_and_its_rows_name_them_as_its_own`. Uzivo nije provjereno.
Ispravak 2026-11-29 (korisnik: "ne treba kopirati, treba linkirati na postojece, a sve nove promjene idu u projekt"; "prepisuju se samo linkovi"; "ne treba dirati postojece, treba samo posrednicka kocka koja preusmjerava, jer se bazi ne pristupa direktno"): prethodni popravak (`bring_products`: kopija mape `products` baze u projekt i prepisivanje adresa) je UKLONJEN iz koda; `copy_base_into_story` opet upisuje samo retke, s adresama koje imenuju proizvode baze (linkovi). Projekt "Nogometni kamp" vracen je iz kopije baza napravljene prije popravka (adrese opet imenuju bazu); 1965 datoteka koje je popravak kopirao u njegovu mapu `products` (34 MB) jos su tamo, jer mapa projekta ne dopusta brisanje. Pravilo: projekt drzi samo linkove na ono sto je baza napravila; bazi se ne pristupa izravno nego kroz posrednicku kocku koja adresu proizvoda baze preusmjerava na njezinu datoteku; sto projekt napravi novo, pise u svoju mapu. Posrednicka kocka JOS NIJE IZVEDENA: projekt napravljen iz baze i dalje ne pokazuje postere, filmstrip ni trake AI kadrova baze. Primjeri samo za citanje ostaju (`addresses.rs`, `clip_sources.rs`).
Odluka 2026-11-29 (korisnik, nakon ispravka iznad: "jos jednostavnije da kopiras bazu ingesta (ne klipove) u projektnu bazu"): vrijedi kopija baze bez klipova, a ne posrednicka kocka. `bring_products` je VRACEN u `copy_base_into_story` (kod kao u 96c3f58): uz retke baze u projekt se kopira i mapa `products` baze (posteri, filmstripovi, trake AI kadrova, slike izjava), a adrese u kopiranim retcima postaju adrese projekta (i adrese valova u bazi); klipovi (`original`, `proxy`) ostaju u bazi i linkaju se. Programi u `target/release` glavne mape izgradeni su s tim kodom. Projekt "Nogometni kamp" je u ovom trenutku u stanju linkova (vracen iz kopije); popravak na njemu jos nije ponovno izveden i ceka korisnikov pristanak. Uzivo nije provjereno: nakon prvog popravka (21:05) nijedna forma nije otvorena.
Proba uzivo 2026-11-29 (korisnik, slika AI Media Assista nakon popravka projekta "Nogometni kamp"): posteri, filmstrip, val i slika izjave se vide; kopija baze bez klipova radi. Popravak istog dana (korisnik: "iako je otvoren zoom fokus strelica nije na njoj"; log: zoom otvoren, strelice `step_back_frame` isle su na panel Pool, playhead stoji na 275): dok je zoom source timelinea prikazan, tipka je tipka source timelinea, koji god panel imao tipkovnicu (`qnc-panel-focus` `route_once`, `qnc-source-timeline` `zoom_shown`); otvaranje zooma (desni klik u slot, Ctrl+E) stavlja tipkovnicu na source timeline. Pravilo 3a: prozor preko forme ima svoje tipke. Testovi `qnc-panel-focus` (zlatne tablice), `qnc-source-timeline`; novog testa nema. Uzivo nije provjereno.
Izvedeno 2026-11-29 (korisnik: "nista od onog sto sam trazio da se doda u postavke nisi ucinio... ovo je softver za brzu montazu vijesti, tu postavke mogu ekstremno pomoci; to bi bila neka vrsta wizard-skripti; pogledaj formu postavki, ona vec ima neke od tih elemenata"; "broj slika u zumu trebao bi biti dio postavki"): navike montaze. Nova kocka `crates/qnc-edit-habits` (+ ugovor modula): gdje aplikacija na istu gestu moze raditi na vise nacina, nacin je navika koju korisnik bira u Postavkama, ne kod. Navike nabraja ugovor `contracts/edit-habits.json` (sifra, izbori, zadano = ono sto je aplikacija radila prije); izbor je u mapi korisnika (`data/users/<korisnik>/edit-habits.json`); kocka pita `qnc_edit_habits::is(sifra)` ili `choice(sifra)` i datoteku ne cita sama; cita se jednom po pokretanju forme. Nova navika je redak ugovora, njezini tekstovi (`habit.<sifra>`, `.hint`, `.<izbor>` u rjecniku wizarda) i kocka koja je pita. Nova kocka pogleda `crates/qnc-edit-habits-view`: grupa "Navike montaze" u Postavkama, tab Korisnik (`contracts/ui/settings.layout.json`, `qnc-settings-board` `Group::Habits`), jedan redak po navici s opisom, crtano kockom stila. Prva navika: `click_keeps` (lijevi klik uz uzeti IN ili OUT na source timelineu sprema oznaku kao Enter, ili samo mice playhead; zadano: samo mice, kao dosad), pita je `qnc-source-timeline`. NIJE izvedeno, a korisnik je odlucio da budu postavke: broj slika u zoomu (ceka koje izbore korisnik zeli), je li A1 Storyja zakljucan, sto player radi kad nestane zvucni uredaj, koliko se cuva povijest projekta. Testovi `qnc-edit-habits` (2), `qnc-settings-board`, `qnc-source-timeline`, `qnc-wizard-text`; conformance 15 kao prije. Uzivo nije provjereno.
Pravilo 2026-11-29 (korisnik: "baza je jedina istina, postavka sluzi kao alat za ubrzanje rada; prilikom kreiranja se uzima ili ne uzima i zapise u bazu projekta"; "cilj je omoguciti i novinarima koji ne koriste sortkate i makroe da brzo rade: izaberu preddefinirani template i bez da poznaju montazu dobiju tehnicki ispravnu montazu samo osnovnim sortkatima ili misem"; "ne bi to zvao navike, to bi trebao biti dio Advanced postavki koje se koriste za kreiranje custom templatea... podijeljeno po grupama"): upisano u 3a kao "Postavke montaze". Prijedlog grupa i sto se od njega uklapa u model montaze dan je korisniku u razgovoru (rez i ton, izjave, pokrivalice, kretanje i trim, prica, tekst i grafika, makro naredbe); nista od toga jos nije izvedeno. Grupa "Navike montaze" u tabu Korisnik (od istog dana) ostaje samo za osobne izbore i ceka novo ime.
Odluke 2026-11-29 (korisnik: "standardni projekti su 50i, projekt 50p se izvozi kao 50i, to je trenutni tv standard (u ntsc je 60i); vijesti bi trebale biti blagi, a breaking news su ista vrsta, ali mora se brzo napraviti; osnovne postavke svih templatea (koji su zakljucani) drzao bih bez pomocnika, oni su tehnicka osnova, a mogucnosti bi bile custom postavke kreirane na osnovu zakljucanih templatea"): upisano u 3a "Postavke montaze". Posljedica za izvedbu: nema novih pripremljenih predlozaka; polja pomocnika dolaze u Napredne postavke predloska i u sistemskim predloscima ostaju iskljucena. Nista jos nije izvedeno.
Izvedeno 2026-11-29 (korisnik: "da" na pomocnike u slikama timecodea i na rezove 50p price na granici timecodea), prvi pomocnik montaze: J i L tona novog spoja. Napredne postavke predloska imaju novu grupu "Rez i ton (pomocnici novog spoja)" s poljima "L tona na novom spoju" i "J tona na novom spoju" u slikama timecodea, 0 = bez (`contracts/ui/project.layout.json`: `edit.join_l_tc_frames`, `edit.join_j_tc_frames`, izbori 0-8; tekstovi `project.cut_and_sound`, `project.join_*`). Zakljucani predlosci ih nemaju (pomocnik iskljucen). Vlasnik price ih uzima kad spoj nastane: `qnc-program-db` `soften_new_join` (poziva ga `create_segment` i `append_segments`, u istoj transakciji i istom koraku Unda) upisuje L segmenta prije i J novog segmenta kao zvuk tog spoja (`a1_tail_frames`, `a1_lead_frames`), isto sto korisnik rucno radi na rezu; u prici od 50 ili 60 slika u sekundi dvije slike za svaku sliku timecodea. Ne uzima se: bez postavke, prvi segment i lead, strana kojoj je A1 iskljucen (pauza, neprocitan OFF), strana koju pravilo spoja odbija (A1 Tona ne ide u Off); spoj koji ga odbije ostaje obican rez. Sto je upisano vise ne prati postavku. Test `a_new_join_takes_the_projects_helper_and_keeps_it_written`; testovi `qnc-program-db` (69), `qnc-project-texts`, `qnc-project-advanced-view`, `qnc-project-blocks`, `qnc-ui-text`. Nije izvedeno: ostali pomocnici (pretapanje A1, duljina Smootha i Blica, zadani spoj slozene izjave, pokrivalice, izjave), rezovi 50p price na granici timecodea, provjera sto izvoz u 50i radi s rezom na neparnoj slici. Uzivo nije provjereno.
Nalaz i odluka 2026-11-29 (korisnik: "jedno je export, drugo je montaza source materijala; nekad treba i izvoz 50p, a nekad 50i; montaza je uvijek po postavci source materijala"). Nalaz citanjem koda izvoza (`qnc-program-render` `interlaced_encode`, `tools/qnc-export`, `qnc-unit-join`): za isprepleteni izlaz jedinice se renderiraju progresivno (FFV1) u stopi price, spoje, i tek tada jednom pretvore u 50i filtrom koji uzima parove slika od prve slike programa; rez na neparnoj slici 50p price daje jednu izlaznu sliku s poluslikama dvaju kadrova, a nista (prica, playlista, izvoz) ne gleda parnost. Sto biva sa zadnjom slikom neparne ukupne duljine nije izmjereno. Odluka: montaza se ne ogranicava; prijedlog da prica od 50 slika drzi rezove na parnoj slici i da strelica ide dvije slike je ODBACEN, pravilo u 3a ispravljeno. Otvoreno: sto izvoz u 50i radi s rezom na neparnoj slici (prijedlog dan korisniku: izvoz pomakne rez SLIKE za jednu sliku na granicu, ton ostaje, izvoz 50p netaknut). Nista nije izvedeno.
Smjer 2026-11-29 (korisnik: "je li moguce koristiti Skill kao alate u montazi"; "da, ali ja bih imao template naredbi za Skills, jer novinar mozda ne zna postaviti pravi upit i naredbu AI-u; pitanja bi mogla biti vezana za nase kvazi makroe"): upisano u 3a kao "Recepti (Skills)". Nista nije izvedeno; LLM postavka (`data/llm.qncllm`) i dalje se samo zapisuje.
Odluka 2026-11-29 (korisnik: AI recepata "mora biti lokalni na laptopu ili malim edge uredajima (naprimjer NVIDIA Orin Nano ili slicnima)"): upisano u 3a "Recepti (Skills)". Posljedica: nema modela u oblaku; AI naredbe su izbor medu recenicama prijepisa (pretraga po smislu malim visejezicnim modelom, poredak po pravilima), a naredbe koje pisu novi tekst (nacrt OFF-a) ovise o tome koliko mali lokalni model zna hrvatski i nisu u prvom krugu. Nista nije izvedeno ni izmjereno.
Audit Scripta 2026-11-30 (korisnik: "napravi audit skripta, ne znam koju verziju gledas"). Nalaz o zapisu: izmjene MA Scripta od 27. 11. nisu bile zapisane ovdje ni u `docs/razvoj/2026-11-27.md`, pa ih dopisujem iz gita: (d568774) stupci CG i kadrovi/napomene uklonjeni, blok preko sirine s potpisom iz izjave; (d4c8375) zaglavlje priloga je zasebna forma `apps/qnc-story-header-form` koju otvara "Idi na Script" kad baza nema pricu, nakon potvrde otvara MA Script (`qnc-story-header-view`, `qnc-ai-open` `go_to_script`, `qnc-ingest-base` `my_story_of_base`); (045ac9f) scenarij je tablica kao pisani obrazac: najava i odjava uokvirene, zatim oznaka i vrijeme | tekst za citanje | napomene i B-roll, a izjave napravljene u AI Media Assistu koje nijedan blok ne koristi cekaju ispod tablice s gumbom "U pricu" (`script_add_statement`, `qnc-script-panel` `table.rs`). Popravci: (1) izjava koja ceka, slozena izjava bez izabranog bloka i izjava prijepisa ulazile su kao prva vrsta klipa profila, sto je u zadanom profilu "TV prilog" IT (neton), ne IZJAVA; sada `ScriptView::statement_kind` (`KindSpec.statement`, u `tv_prilog.json` na `sot`; profil spremljen u projektu prije toga: prva vrsta klipa s `cues`). (2) klik na drugi blok teksta dok je u editoru nespremljen tekst vise ga ne zamjenjuje: blok se izabere, editor ostaje, poruka `script.save_first` (`Script::editor_unsaved`). Pravilo korisnika "ingest podaci su izvorni, projektni podaci su projektni" upisano u 3a (Izjave). Otvoreno iz audita: zaglavlje se jos crta na vrhu Scripta; izjava se moze spremiti bez potpisa; stanje pregleda urednika i lektora nije u bazi; pisanje je u lebdecem okviru, ne u bloku. Testovi (release) `qnc-script` (17, novi `a_statement_goes_in_as_the_kind_the_profile_says_not_as_the_first_clip_kind`), `qnc-script-profile`, `qnc-script-profile-editor`, `qnc-script-panel`, `qnc-script-writer-panel`, `qnc-ui-text`. Za popravak (2) nema testa. Uzivo nije provjereno.
Izvedeno 2026-11-30 (korisnik: "napravi mi Skript formu kao Premium dizajn formu (ne tehnicku nego logicku)"; "mjesto gdje je inace source timeline moze biti okvir za pisanje i edit teksta"; "iznad dugmici, iznad wrap segmenti offovi i izjave, najava ide na vrh izvan samog priloga"; "naredbe u lijevom dijelu iznad teksta, u desnom najava, off i ostalo"; "izjave trebaju imati timecode od-do, naziv klipa i potpise, sve na lijevoj strani"; "u obrascu koji vidi novinar ne treba desna strana... sakriveni dropdown prostor ispod offa i izjava"; "u desnoj strani mogu biti prijedlozi ili kategorije pokrivalica"): pravilo upisano u 3a (Forma Script). `qnc-script-writer-panel` `show` slozen ponovno: traka u jednom retku (naziv, tri duljine, Na pregled, Kopiraj, Nacrt, Posalji u S-Story), bez zaglavlja priloga; blokovi voditelja prije prvog bloka priloga stoje iznad priloga i ne listaju se; prilog su redovi bez tablice i okvira (`qnc-script-panel` `table::line`: lijevo oznaka i trajanje, kod izjave i TC od-do, klip i potpis; desno tekst; izabrani blok uokviren i samo on pokazuje gumbe), odjava je zadnji red; kadrovi i napomene su prostor ispod teksta koji se otvara (`notes_drop`: zeljeni kadrovi OFF-a kroz `FIELD_TEXT` s `@broll`, polja koja profil stavlja desno; otvoreno je izbor prozora), pokrivalice OFF-a desno od teksta kad ih ima; izjave koje cekaju su stupac kartica desno (`waiting_cards`); iznad okvira red: lijevo prijedlog B-rolla (jedina naredba koja danas postoji), desno gumbi vrsta; okvir pisanja je stalno na dnu (uredivac vrste, redak vrste klipa ili uputa), u njemu samo tekst (polje zeljenih kadrova izaslo je iz okvira). Iz panela uklonjen prikaz snimanja (MA Script ne snima). Stare funkcije tablice (`table::block`, `head`, `anchor`, `waiting`) vise nitko ne zove, jos nisu obrisane. Kategorije pokrivalica desno nisu izvedene (pogled scenarija nema oznake kadrova). Testovi (release) `qnc-script-panel`, `qnc-script-writer-panel`, `qnc-ui-text`. Uzivo nije provjereno: raspored nisam vidio na ekranu.
Izvedeno 2026-11-30 (korisnik: "kategorije pokrivalica mogle bi se pomocu dropdown birati iz prikupljenih informacija koje je u bazu zapisao SigLIP ... i ono sto upise novinar"): u prostoru ispod teksta OFF-a uz polje zeljenih kadrova stoji izbor "+ kategorija pokrivalica": kategorije su oznake upotrebljivih kadrova poola (`qnc-side-pieces` ih broji iz pogleda AI pokrivalica, najvise kadrova prvo; `ScriptView.cover_categories`, `Script::set_cover_categories`), izabrana se dopisuje u zeljene kadrove bloka uz ono sto je novinar upisao (`FIELD_SET` s `@broll`, isti zapis `broll_note` po kojem prijedlog B-rolla trazi). Forma bez AI pokrivalica nema izbora. Usput nadena greska: promjena projekta (i prvo ucitavanje) vracala je skriptu na zadano i gubila `text_only`, pa je MA Script nakon ucitavanja projekta opet mogao snimati tipkom; sada `text_only` ostaje. Testovi (release) `qnc-script`, `qnc-script-panel`, `qnc-script-writer-panel`, `qnc-side-pieces`, `qnc-ui-text`; za izbor kategorije i za `text_only` nema testa. Uzivo nije provjereno.
Izvedeno 2026-11-30 (korisnik: "zavrsi poceto"; "izjava se ne moze kreirati bez potpisa"; "u skriptu se u biti slozi tekstualni kostur"): (1) Dodaj izjavu ne sprema izjavu bez imena: Spremi u pitanju potpisa s praznim imenom ne pise nista, pitanje ostaje otvoreno s porukom `statement.caption_needed` i onim sto je upisano kao uloga (`qnc-short-save` `caption_needed`); pravilo u 3a (Izjave). Izjave spremljene prije bez potpisa ostaju kakve jesu. (2) Naredba "Slozi kostur" u redu gumba Scripta (lijevo, `qnc-script` `SKELETON` = `script_skeleton`, katalog bez tipke, tekstovi `writer.skeleton*`): sve izjave koje cekaju idu u prilog jednim klikom, iza izabranog bloka ili na kraj; siva kad nijedna ne ceka. Upis je jedan posao u pozadini, ali svaka izjava je svoj korak Unda (baza scenarija nema upis vise blokova u jednom koraku). (3) Iz `qnc-script-panel` `table.rs` obrisane funkcije stare tablice koje nitko ne zove (`Columns`, `row`, `head`, `block`, `notes`, `anchor`, `waiting`). Testovi (release) `qnc-short-save` (prosiren test pitanja potpisa), `qnc-script`, `qnc-script-panel`, `qnc-script-writer-panel`, `qnc-ui-text`, `qnc-keyboard-shortcut`; za "Slozi kostur" nema testa. Otvoreno: stanje pregleda (pisanje, poslano, dorada, odobreno) i poslana verzija u bazi; naredbe Skrati, Zamijeni i Izbaci izjavu (traze izvrsitelja recepata); karaoke u MA Audiju. Uzivo nije provjereno.
Izmjena 2026-11-30 (korisnik: "editor prozor za pisanje je previsok; informacija, brojenje rijeci i priblizno trajanje moze biti iznad teksta"): okvir pisanja u MA Scriptu je visok 150 tocaka (prije 236), najvise 30 % visine forme (prije 42 %). Broj rijeci i priblizno trajanje stoje u retku iznad teksta uz naslov (`qnc-text-source-editor`: redak ispod teksta uklonjen, tekst uzima svu visinu); isto vrijedi za editor teksta u panelu scenarija MA Audija (ista kocka). Pravilo u 3a (Forma Script). Testovi (release) `qnc-script-panel`, `qnc-script-writer-panel`. Uzivo nije provjereno.
Popravak i izmjena 2026-11-30 (korisnik: "ne rade ti gumbi za premjestanje redoslijeda izjava i ofova; u stupcu s lijeve strane trebaju biti i TC od-do i trajanje izjava; editor offa moze biti podijeljen na nacin da se moze otvoriti donji dio (polja za upisivanje prijedloga pokrivalica), a kad upise to moze Hide"): (1) Gumbi bloka (gore, dolje, ukloni, otvori) i redak koji otvara napomene nisu primali klik: red price bio je vlastiti widget preko cijelog reda, nacrtan poslije njih, pa je uzimao njihove klikove. Red vise nije widget; blok bira klik u red izvan njegovih gumba i napomena (`qnc-script-panel` `table::line`). (2) Lijevo uz izjavu stoji TC od-do s duljinom; slozena izjava ima redak za svaki dio (1., 2., ...), a iznad teksta dijela ostaje samo njegov broj. (3) Okvir pisanja OFF-a ima ispod teksta redak "Kadrovi koje zelim (B-roll)" koji se otvara i skriva (`qnc-text-source-editor` `Second.open`, `Answer::SecondOpen`; otvoreno je izbor prozora), obojen kad je nesto upisano; okvir naraste za polje. Upisano se sprema s tekstom (`EDITOR_NOTE`, isti zapis kao prostor ispod OFF-a u prilogu, gdje ostaje i izbor kategorije). Pravila u 3a (Forma Script). Testovi (release) `qnc-script-panel`, `qnc-script-writer-panel`; novog testa nema. Uzivo nije provjereno.
Ispravak 2026-11-30 (korisnik: "kadrove koje zelim ne na taj nacin.. prostor gdje se pise off ima podjelu.. kad se pise off ne vidi se dio gdje dajes zelje ili upit za pokrivalice.. on je hide. dugme za otvaranje moze biti s desne strane da se ne gubi visina"; zamjenjuje tocku (3) prethodnog zapisa): redak ispod teksta OFF-a je uklonjen. Dio za pokrivalice je skriven dok se pise OFF; gumb "Pokrivalice" na desnoj strani retka naslova okvira ga otvara i skriva (upaljen dok je otvoren, tocka uz naziv kad je nesto upisano a dio skriven). Otvoren stoji desno od teksta (38 % sirine, naziv polja iznad), okvir zadrzava visinu 150 tocaka, najvise 30 % forme (`qnc-text-source-editor` `Second.button`, `SECOND_SHARE`; `SECOND_HEIGHT` i `SECOND_CLOSED` uklonjeni; `qnc-script-writer-panel` vise ne povecava okvir). Tekst `writer.covers_button`. Pravilo u 3a (Forma Script). Testovi (release) `qnc-text-source-editor`, `qnc-script-panel`, `qnc-script-writer-panel`, `qnc-ui-text`; novog testa nema. Uzivo nije provjereno.
Popravak 2026-11-30 (korisnik: "krivo izrezuje rijeci, ne dodaje razmak za ritam govora"; log i baza projekta "nogometni kamp", samo citanje: u bloku 4 obrisano "7440" pa "cetrdeset", rez 2243-2295): rez teksta izjave (`qnc-script` `text_cut`) stavljao je rezove tocno na vremena rijeci iz prijepisa, a ona su nekoliko slika pored glasa (val A1: "doza" dana od 2295, glas pocinje na 2293; rijeci se dodiruju bez pauze, 2267/2295/2320). Sada rez koji padne u glas ide na najblizu tisinu unutar 1/12 s i zadrzava jednu sliku tisine kao dah; rez u tisini ostaje (`text_edit::settled_on_quiet`, `quiet_level`: prag kao kraj glasa na source timelineu; val se cita uz upis, izvan niti forme, `qnc-artifact-db`; zapis `script-text-cut` u logu s rezom po rijecima i po tisini). Na istom primjeru pocetak "doza" ide s 2295 na 2292. Pravilo u 3a (Forma Script). NIJE popravljeno, a vidi se u istim podacima: tekst prijepisa ne odgovara izgovorenom, pa se brise kriva rijec: "7440" stoji na mjestu gdje je izgovoreno "cetiristo" (2243-2267; ispravak hrvatskim modelom ostavio je Parakeetov broj uz ispisane rijeci "sedam tisuca ... cetrdeset"), "sada" (2149-2153) lezi unutar "za" (2143-2171) pa ga blok ne pokazuje, "o isporukuplaniramo", "pocetkom pocetkom", "dvije 2027.". To je posao u ispravku prijepisa (`qnc-transcript-db` `correct.rs`), ne u rezu. Pauza koja se dodaje (tisina izmedu dijelova) nije uvedena: dio izjave ima `gap_before`, ali to je slika bez tona, ne ton prostorije. Primjeri samo za citanje: `qnc-transcript-db/examples/word_times.rs`, `qnc-content-artifacts/examples/wave_range.rs`. Test `a_cut_in_voice_goes_to_the_quiet_beside_it_and_keeps_a_breath`; testovi (release) `qnc-script` (18). Uzivo nije provjereno.
Popravak i izvedeno 2026-11-30 (korisnik: "bio sam izbrisao izjavu i kreirao je ponovo.. ona je zadrzala prethodno upisanu, zadrzala obrisanu, nije dodala novu .. audit dodavanja izjava, dodaj undo i History"). Audit (log i baza projekta "nogometni kamp", samo citanje): izjava `..._shot_001` (2079-2935, "Doktor Ljubic") usla je u Script kao blok 4 i rezana po tekstu; zatim je obrisana u poolu i napravljena ponovo s istim IN/OUT ("Dr.Ljubic"). Sifra se NIJE ponovila (nova je `_shot_002`, brojac `virtual_shot_numbers` radi), ali blok 4 pamti sifru obrisane izjave: pisao je "izjava obrisana", a nova izjava cekala je desno kao jos jedna. Uz to dodavanje izjave bila su dva upisa (izjava, pa potpis), a izjave nisu imale Undo. Pravila upisana u 3a (Izjave). (1) `qnc-virtual-shots` `heirs`: sto je nastalo iz obrisane izjave ide jedinoj izjavi jednog raspona na istom klipu koja ga cijelog pokriva i iz koje nista drugo nije nastalo; Script to primijeni pri citanju (`qnc-script` `with_heirs`, `qnc-script-db` `Block::played`), cue sheet isto (`tools/qnc-export`); u bazi bloka ostaje stara sifra (nista se ne pise pri citanju). (2) Izjava se sprema cijela jednim upisom (`Operation::SaveShort` s potpisom i dijelovima, `NewShort`, `save_new_now`; `qnc-short-save` i `qnc-base-statements` je tako pisu, kopija iz baze s `copied` nije korak Unda). (3) Undo i Redo izjava iz dnevnika projekta (`Operation::Undo`, `Redo`, `step_now`, `PoolShotsReader::step`, `take_refused`; koraci: spremanje, brisanje, fino podesavanje, dijelovi, potpis; slike izjave su labavi stupci). Backspace i Shift+Backspace na panelu Izjave idu izjavama (`qnc-panel-focus` route, `qnc-editorial-application`); nakon brisanja poruka `statement.removed_undo`. Povijest projekta (Ctrl+Shift+H) ove upise vec pokazuje. Brisanje izjave i njezinih dijelova je sve ili nista. Nije izvedeno: Undo finog podesavanja ne radi ponovno slike IN/OUT izjave (ostaju od podesene); izjave napravljene prije ove izmjene nisu koraci Unda; potpis postojece izjave se i dalje ne moze urediti u sucelju (zato je korisnik brisao i pravio ponovno); `qnc-editorial-application` je 3 retka dalje iznad svoje granice velicine (514, granica 495, bila je prekoracena i prije). Testovi (release): `qnc-virtual-shots` (15, tri nova: Undo/Redo kroz pravog posrednika, kopija nije korak, pravilo nasljednika), `qnc-script` (19, novi `a_block_of_a_deleted_statement_is_the_statements_made_again_on_its_clip`), `qnc-script-db`, `qnc-short-save`, `qnc-panel-focus`, `qnc-editorial-application`, `qnc-cue-sheet`, `qnc-ui-text`; conformance 15 kao prije. Za tipku na panelu Izjave nema testa. Uzivo nije provjereno.
Izvedeno 2026-11-30 (korisnik: "dodaj uredivanje potpisa postojece izjave"): pravilo u 3a (Izjave). AI Media Assist ima u zaglavlju source timelinea gumb "Potpis" (`statement_caption_edit`, katalog bez tipke; `contracts/ui/ai-editorial.layout.json`, izmedu Azuriraj i Idi na Script), aktivan kad je izjava izabrana. Otvara isto pitanje potpisa kao nova izjava, s imenom i ulogom koje izjava ima (`qnc-short-save` `edit_caption`, `CAPTION_EDIT`, `Writing.shot_id`); Spremi pise samo potpis (`set_caption_now`, jedan korak Unda, vidi se u povijesti projekta), bez imena pitanje ostaje otvoreno. IN/OUT, slike i oznake source timelinea ostaju (`Saved.caption`). Script cita potpis iz izjave pri sljedecem citanju. Testovi (release) `qnc-short-save` (prosiren test pitanja potpisa), `qnc-editorial-application`, `qnc-keyboard-shortcut`, `qnc-ui-text`; `--check-contracts` AI Media Assista prolazi; conformance 15 kao prije. Sam upis potpisa kroz gumb nema test. Uzivo nije provjereno.
Popravak 2026-11-30 (korisnik: "popravi spajanje prijepisa"). Nalaz (baza kartice i baza projekta "nogometni kamp", samo citanje): u bazi kartice prijepis istog klipa je cist ("zasada primio sedam tisuca cetiristo cetrdeset doza ... osamdeset posto ... o planiramo ... dvije tisuce dvadeset sedam godine"); pokvario ga je ponovni fini prolaz raspona 2079-2925 pri Dodaj izjavu. Fini model (wav2vec2) pise broj znamenkama kao jednu rijec ("7440", "80", "2027.") i ponekad slijepi dvije rijeci ("isporukuplaniramo"); ispravak (`qnc-transcript-db` `correct.rs`) je tom rijecju prepisao jednu od vise ispisanih rijeci broja i ostavio ostale ("sedam tisuca 7440 cetrdeset", "dvije 2027."), slijepljenom prepisao "planiramo", a dodanu rijec "sada" ostavio s vremenom finog modela unutar rijeci "za" (2149-2153 u 2143-2171), pa je blok scenarija nije pokazivao. Pravilo upisano u 3a (Ingest, tray, AI). Sada: (1) znamenke finog modela ne prepisuju grubu rijec bez znamenki kad uz nju (do pola sekunde) stoji gruba rijec koju fini model nije cuo (broj ispisan u vise rijeci ostaje); uz jednu grubu rijec i dalje je ispravljaju ("jedna," -> "1969.,"); (2) fina rijec koja je gruba rijec slijepljena s grubom rijeci u blizini (do tri mjesta) ne prepisuje je (`runs_together`); (3) dodana rijec ulazi redom kojim je izgovorena (od dvije s istim pocetkom kraca prva) i dijeli vrijeme s rijeci u koju pada. "pocetkom pocetkom" i "o" su u Parakeetovu prijepisu (dva razlicita vremena), nisu od spajanja. Postojeci pokvareni prijepis u projektu se ne popravlja sam: ponovni prolaz ga cita kao grubi; treba obrisati prijepis klipa na kartici (X) da se napravi ponovno. Test `a_number_spelled_in_several_words_two_words_run_together_and_a_word_inside_another_stay_right` (rijeci i vremena te izjave); testovi (release) `qnc-transcript-db` (17), `qnc-transcribe-run`, `qnc-transcript`. Sto fini model stvarno daje za taj raspon nisam procitao (izveo sam ga iz dva spremljena prijepisa). Uzivo nije provjereno.
Izvedeno i dopuna 2026-11-30 (korisnik: "obrisi prijepis tog klipa i napravi ga ponovo"; zatim: "prijepis se ne smije editirati na source ingest materijalu, pravilo: sve promjene se zapisuju u projekt bazu, ne u Ingest bazu"). Pravilo upisano u 3a (Izjave). Prijepis klipa Mironik 3798 (`clip-13b63816-...`) u projektu "nogometni kamp" obrisan je i napravljen ponovno, cijeli, brzim pa finim prolazom kroz red prijepisa projekta (novi primjer `qnc-transcribe-queue/examples/redo.rs`, pise u aktivni projekt, samo uz korisnikovu rijec). Pisano je samo u bazu projekta; baza kartice je samo citana i nije promijenjena (datoteka od 29. 11. 18:23, prijepis i dalje Parakeetov). Prvi novi prijepis imao je "sada za" umjesto "za sada": fini model je rijeci "za" dao vrijeme nakon pocetka rijeci "sada". Popravak u `correct.rs`: dodana rijec ulazi izmedu grubih rijeci izmedu kojih ju je fini model izgovorio (njegov red rijeci je sigurniji od njegovih vremena), a kad pada u vrijeme rijeci iza sebe, dijele to vrijeme po broju slova. Nakon toga prijepis raspona izjave glasi: "nas zavod je za sada primio sedam tisuca cetiristo cetrdeset doza cjepiva protiv gripe sto predstavlja osamdeset posto narucenih kolicina sljedecu isporuku o planiramo negdje dobiti pocetkom pocetkom dvije tisuce dvadeset sedam godine" (procitano iz baze projekta). Test prosiren (vrijeme "za" nakon pocetka "sada"); testovi (release) `qnc-transcript-db` (17). Otvoreno prema novom pravilu: dok forma radi na bazi kartice prije nego projekt postoji (Breaking news), ponovni fini prolaz pri Dodaj izjavu pise u bazu kartice; to nije promijenjeno i ceka odluku. Blok 4 scenarija i dalje drzi tekst i rezove sa starog prijepisa.
Izvedeno 2026-11-30 (korisnik: "fini prolaz se radi da bi korisnik imao pravilno napisan prijepis izjave... ako wav2vec moze napraviti popravke prije nego zatrebaju korisniku, to je idealno, a najidealnije bi bilo kad bi imali brzi model koji ispravno prepisuje hrvatski govor"). Nalaz: fini prolaz je pokretala samo otvorena forma (panel prijepisa, kad red nema posla) i Dodaj izjavu; pozadinski radnik ingesta radio je samo Parakeet, pa je ispravak stizao tek kad ga korisnik vec treba (izmjereno danas: klip od 98 s, grubi 24 s, fini 60 s). Pravilo upisano u 3a (Ingest, tray, AI). (1) `tools/qnc-ingest-worker` `transcribe.rs` `fine_pass`: u hrvatskom projektu s instaliranim finim modelom radnik, kad red nema grubog posla i gotovi su kopija, valovi i filmstripovi, trazi od reda sljedeci dio koji je cuo samo grubi model (jedan po jedan; dio ciji je fini prolaz pao ili je u ovom radu vec trazen ne trazi se ponovno). Radi uz AI korake: posebna zastavica (`fine`) drzi radnika do kraja finog prolaza, a korak prijepisa je za ostale korake gotov cim je sve grubo prepisano (pouka od 19. 11.: fini prolaz brojan kao posao prijepisa drzao je AI kadrove i filmstripove). X na prijepisu u prozoru uvoza zaustavlja i njega. Stavke finog prolaza u redu ne govore je li klip cut (`ai_takes` gleda samo grube). (2) `qnc-transcript-db` `heard_by`, `qnc-transcript` `repass`: Dodaj izjavu i dvoklik na rijec ne traze ponovni fini prolaz raspona koji je hrvatski model vec cijeli cuo (drugi prolaz ne ispravlja nista, a cita ispravljeno kao grubo). Time ponovni prolaz pri Dodaj izjavu vise ne pise u bazu kartice kad je ingest zavrsio fini prolaz (otvoreno pitanje od danas); dok fini prolaz jos nije stigao do tog dijela, i dalje pise. Brzi model koji ispravno prepisuje hrvatski nije trazen ni mjeren: treba ga izmjeriti na ovom racunalu, a svako preuzimanje modela trazi korisnikovu dozvolu. Test `the_fine_pass_hears_what_only_the_rough_one_heard` prosiren; testovi (release) `qnc-transcript-db` (17), `qnc-transcript` (11), `cargo check` radnika. Fini prolaz radnika nema test i nije pokrenut uzivo (radnik koji radi je stara gradnja).
Mjerenje 2026-11-30 (korisnik: "pripremi popis kandidata"; "da, preuzmi kandidata 1 i izmjeri"). Uz dozvolu korisnika preuzet je hrvatski NVIDIA FastConformer-Hybrid Large PC kao ONNX (Hugging Face `OpenVoiceOS/stt_hr_fastconformer_hybrid_large_pc_onnx`, licenca CC-BY-4.0: `model.onnx` 456 585 033 B, `model.int8.onnx` 131 255 950 B, `vocab.txt`, `config.json`, `README.md`; SHA-256 odgovara objavljenom) u `C:\Users\Public\QNC-AI-share\models\stt-hr-fastconformer-hybrid-large-pc-onnx`. Da ga cita sherpa-onnx koji vec imamo, napravljene su kopije s dopisanim metapodacima modela (`vocab_size` 257, `subsampling_factor` 8, `normalize_type` per_feature) u podmapama `sherpa-fp32` i `sherpa-int8` s `tokens.txt`; izvorne datoteke nisu mijenjane. Novi primjer `tools/qnc-transcribe-parakeet/examples/measure.rs` (samo cita: WAV 16 kHz, isti prozori od 30 s kao program Parakeeta) i `sherpa.rs` `open_ctc` (ulaz za mjerenje, nijedan motor ga jos ne koristi). Mjereno na ovom racunalu (i5-1135G7, 2 niti) na prvom kanalu triju klipova kartice (zvuk izvucen u privremenu mapu, kartica i baza samo citane): Mironik 3798 (98 s) Parakeet 11,3 s (8,6x stvarnog vremena), novi model fp32 3,7 s (26,5x; s 4 niti 3,2 s), int8 8,3 s (sporiji, ne koristiti); Mironik 2676 (185 s) Parakeet 22,2 s, novi 7,1 s; Mironik 2679 (224 s) Parakeet 27,1 s, novi 8,8 s. wav2vec2 je jucer za 3798 trebao oko 60 s kroz red (s ucitavanjem). Tekst: na cistom govoru novi model pise ispravnije hrvatski od Parakeeta ("vatrenih", "uzrasta", "starijih", "za sada", "sljedece", "doze", "suigrace", "cinjenica"; Parakeet: "vatreni", "uzraca", "starijiti", "zasada", "slijedece", "dozvol") i stavlja interpunkciju i velika slova; na mjestu gdje govornik zapne slijepi rijeci ("sedam tisucetiristo", "dobiticetko pocetkom"), gdje Parakeet ima "sedam tisuca cetiristo" i "dobiti pocetkom pocetkom"; na tihom i dijalektalnom govoru djeteta (2679) oba su losa, novi ispusta vise. Nije mjereno: tocnost vremena rijeci (CTC, korak 80 ms), WER na vecem uzorku. Nista u aplikaciji jos ne koristi novi model.
Izvedeno i mjereno 2026-11-30 (korisnik: "ima nvidija jos jedan hr model"; "da, preuzmi i probaj Transducer izlaz"; "trebamo rust"). NVIDIA ima tri hrvatska modela (Conformer CTC Large i Conformer Transducer Large iz 2022., samo `.nemo`; FastConformer-Hybrid Large PC, izmjeren ranije danas kroz CTC izlaz). Uz dozvolu korisnika preuzet je `stt_hr_fastconformer_hybrid_large_pc.nemo` (453 672 960 B, Hugging Face `nvidia/stt_hr_fastconformer_hybrid_large_pc`, CC-BY-4.0) u `C:\Users\miron\tools\nemo-export\model`. Python i NeMo NISU instalirani (pokusaj okruzenja nije uspio i napusten je na korisnikovu rijec "trebamo rust"). Novi alat `tools/qnc-nemo-transducer` (Rust): hibridni model ima jedan enkoder i dva izlaza, a ONNX izvoz nosi samo CTC; alat iz tog izvoza pravi `encoder.onnx` (izlaz grafa je ono sto enkoder daje prije CTC glave, uz broj okvira i metapodatke koje cita sherpa-onnx), a `decoder.onnx` (embedding i jedan LSTM) i `joiner.onnx` (tri linearna sloja) pise sam iz tezina `.nemo` datoteke (tar, PyTorch zapis kroz `candle-core`), s `tokens.txt`; protobuf cita i pise vlastitim malim modulom. `inspect` ispisuje ulaze, izlaze, metapodatke i cvorove ONNX datoteke. Izlaz: `...\models\stt-hr-fastconformer-hybrid-large-pc-onnx\sherpa-transducer` (isti oblik mape kao Parakeet, pa ga postojeci program Parakeeta cita bez izmjene). Mjereno istim primjerom `measure` (2 niti): Mironik 3798 (98 s) 4,8 s (20x stvarnog vremena; CTC 3,7 s, Parakeet 11,3 s); 2676 (185 s) 9,8 s; 2679 (224 s) 11,0 s. Tekst: slijepljenih rijeci CTC izlaza nema ("sedam tisuca cetiristo cetrdeset doza", "predskolskog", "planiramo negdje dobiti pocetkom"), hrvatski je ispravan kao kod CTC-a, na 2676 stavlja tocke, zareze i velika slova; na tihom govoru djeteta (2679) cuje vise od CTC-a i citljivije od Parakeeta. Vremena rijeci: pocetak rijeci je pocetak njezina prvog tokena (korak 80 ms), a kraj je pocetak zadnjeg tokena, pa rijec od jednog tokena nema trajanje ("je" 42,47-42,47); to treba rijesiti prije nego ga ista u aplikaciji koristi za rez. Nije mjereno: WER na vecem uzorku, tocnost vremena prema valu. Nista u aplikaciji jos ne koristi model. Conformance 15 kao prije.
Izvedeno 2026-11-30 (korisnik: "da, neka bude jedini prijepis za hrvatske projekte"). Pravilo upisano u 3a (Ingest, tray, AI); pravilo o finom prolazu ingesta od istog dana vrijedi samo za jezik bez motora koji ga cuje sam. (1) `qnc-ai-catalog`: polje `transcribe.alone` (jezik -> motor), `language_transcriber`, `installed_language_transcriber`, `installed_transcribers_in(jezik, kvaliteta)`; katalog `catalogs/ai/catalog.json` ima motor `fastconformer.hr-hybrid-large-pc.transducer.cpu` (program `qnc-transcribe-parakeet`, model `share:models/fastconformer-hr-transducer`, 2 niti, 3 programa odjednom kao Parakeet) i `"alone": {"hr": ...}`. Mapa modela `sherpa-transducer` preimenovana je u `C:\Users\Public\QNC-AI-share\models\fastconformer-hr-transducer`. (2) `qnc-transcribe-run` `transcribe` i `hear_samples_with` uzimaju motor po jeziku projekta, koju god kvalitetu pozivatelj trazi; `qnc-stream-transcript` (prijepis dok klip svira) za hrvatski vise ne trazi fini model. (3) Fini prolaz se ne trazi kad jezik ima svoj motor: `qnc-transcript` (`fine_mark` nema oznake: ni pozadinski fini prolaz ni ponovni prolaz pri Dodaj izjavu i dvokliku), radnik ingesta (`fine` prazan). (4) `qnc-transcribe-jobs` `token_words`: motor ciji tokeni nemaju trajanje (Transducer koji nije TDT) davao je rijeci kraj na pocetku zadnjeg tokena, pa rijec od jednog tokena nije trajala; sada rijec traje do sljedece rijeci, najvise 0,24 s od pocetka zadnjeg tokena. Parakeet (tokeni s trajanjem) nepromijenjen. Novi primjer `qnc-transcribe-run/examples/hear_wav.rs` (samo cita: WAV kroz motor koji katalog daje jeziku, kroz pravi program prijepisa). Postojeci prijepisi projekata (Parakeet i wav2vec2) ostaju kakvi jesu; novi model cuje samo ono sto se od sada prepisuje. wav2vec2 ostaje za vremena slova (`letters`) i za jezike bez svog motora. Testovi (release): `qnc-ai-catalog` (6, novi `a_language_one_engine_hears_alone_is_its_and_another_language_has_none`), `qnc-transcribe-jobs` (novi `a_word_of_tokens_without_a_length_lasts_to_the_next_word_or_a_little`), `qnc-transcribe-run`, `qnc-transcript`, `qnc-stream-transcript`, `qnc-ai-catalog-edit`; `cargo check` radnika.
Mjerenje 2026-11-30 (korisnik: "80 ms je puno"; "da, kreni, izmjeri na klipu 3798"). Novi primjer `qnc-transcribe-run/examples/word_times.rs` (samo cita WAV): vremena rijeci koja daje motor jezika usporedena s mjestom gdje je rijec izgovorena (poravnavac slova ovog racunala, wav2vec2, poznate rijeci polozene na govor), i ista vremena nakon pomicanja na zvuk (`qnc-word-align`, slike od 1/50 s). Klip Mironik 3798, tri raspona (5-27 s, 41-63 s, 66-94 s; 128 rijeci). Pocetak rijeci je u prosjeku pored izgovorenog: novi model 100-107 ms (najvise 250-260 ms, jedna rijec 1120 ms), Parakeet 73-106 ms (najvise 260 ms, dvije rijeci preko 1 s); kraj rijeci 153-163 ms (novi) i 130-152 ms (Parakeet). Novi model dakle nije losiji od Parakeeta, a korak od 80 ms nije glavni uzrok: oba modela rijec stavljaju i do cetvrt sekunde pored glasa. Pomicanje na zvuk ne pomaze pouzdano: pocetak 81-100 ms (prije 100-107), kraj 132-177 ms (prije 153-163), a pojedine rijeci ode dalje (kraj do 1020 ms); u brzom govoru bez stanki nema uspona glasa na koji bi rijec sjela. Zato `qnc-word-align` NIJE uveden u prijepis pri ingestu. Tocna vremena daje samo polaganje slova (wav2vec2): za 22 s govora trebalo je oko 11 s, pa nije za cijelu karticu, ali jest za izjave. Mjerilo je sam poravnavac slova, ne rucno oznacen zvuk. Kod aplikacije nije mijenjan.
Dopuna mjerenja 2026-11-30 (korisnik: "to je sporo"): polaganje slova (wav2vec2) za 23 s govora traje 14,9 s kad je model vec ucitan (prvi put 21-27 s s pokretanjem programa i ucitavanjem modela), dakle sporije od stvarnog vremena; brojka "oko 11 s" iz prethodnog zapisa bila je preniska. Samo prve tri i zadnje tri rijeci raspona (rubovi izjave, po pola sekunde zvuka sa svake strane) traju zajedno 2,6-3,2 s. Primjer `word_times` ispisuje ta vremena. Kod aplikacije nije mijenjan.
Mjerenje 2026-11-30 (korisnik: "to sa rubovima je gatanje, nesigurno"; "potrazi druge hr modele"; "da, kreni, izmjeri 1"). Pretraga: manjeg ili brzeg hrvatskog modela za tocna vremena rijeci nema (CLASSLA wav2vec2 large-slavic i MMS-300M su velicine naseg wav2vec2; NVIDIA Conformer CTC Large samo `.nemo`; Whisper, Canary-1B-v2 i Nemotron su veci i sporiji). Izmjereno polaganje rijeci na CTC izlaz FastConformera koji vec imamo (`model.onnx`, okviri 80 ms): novi primjer `qnc-parakeet-onnx/examples/ctc_times.rs` (samo cita WAV i model: NeMo znacajke od 80 mel pojaseva napisane u Rustu, model kroz ONNX Runtime uz aplikaciju, rijeci motora rastavljene na dijelove rjecnika i polozene Viterbijem; `WAVE=1` ispisuje glasnocu svakih 20 ms). Znacajke su ispravne (sam CTC izlaz daje tocan tekst). Brzina: 23 s govora 1,0 s (znacajke 0,3 s, model 0,7 s, polaganje ispod 1 ms). Tocnost prema poravnavacu slova (wav2vec2), klip 3798, tri raspona, 128 rijeci: pocetak 99-109 ms pored (motor 100-107), kraj 77-95 ms (motor 153-163); unutar 40 ms je tek 6-12 pocetaka od 37-48. Polaganje na CTC dakle ne priblizava pocetke rijeci poravnavacu slova; popravlja samo krajeve. Drugi nalaz: mjerilo (wav2vec2) nije pouzdano. Na mjestima gdje glas pocinje nakon ciste tisine (val, bez modela; 3798: 18,86 s, 20,90 s, 25,02 s, 75,18 s, 86,56 s) poravnavac slova stavlja pocetak rijeci 240-280 ms nakon pocetka glasa, a motor i CTC 20-200 ms nakon; na drugima (13,40, 15,78, 71,88, 89,22; 2676: 35,28, 46,04) je poravnavac unutar 40 ms, a motor i CTC do 140 ms pored. Tko je u pravu na prvima (govornik mozda pocinje postapalicom koju nijedan model ne pise) ne da se reci bez slusanja. Zakljucak: nijedan od tri izvora nije pouzdano unutar jedne slike; ranije brojke "100 ms pored" mjerene su mjerilom koje i samo grijesi. Kod aplikacije nije mijenjan.
Mjerenje 2026-11-30 (korisnik: "bitan je rez tekstom"). Primjer `ctc_times` sada mjeri ono sto je bitno: svaka rijec raspona obrisana u tekstu, jedna po jedna, vremenima svakog od tri izvora, po pravilu Scripta (`qnc_script::settled_on_quiet` i `quiet_level`, sada javni; rez ide na tisinu unutar dosega, slike od 1/50 s). Rez je cist kad zvuk stane na tihoj slici i nastavi nakon tihe. Pet raspona (3798: 5-27, 41-63, 66-94 s; 2676: 20-48, 100-128 s), 273 rijeci, doseg 4 slike (1/12 s, kao danas): vremena motora 64 cista reza, polozeno na CTC 63, poravnavac slova (wav2vec2) 41. S dosegom 12 slika: 85, 80, 52. Zakljucak: za rez tekstom vremena motora nisu losija od wav2vec2 (na ovim klipovima su bolja), pa sporo polaganje slova rezu ne pomaze; a tri cetvrtine brisanja jedne rijeci nema cist rez ni s jednim izvorom, jer u tecnom govoru izmedu rijeci nema tisine. To ne rjesava tocnije vrijeme nego ono sto se radi na rezu u glasu. Mjera ne kaze je li izrezana prava rijec, samo pada li rez u tisinu. Kod Scripta nije mijenjan osim sto su dvije funkcije javne.
Ispravak 2026-11-30 (korisnik, nakon sto je novoj izjavi "pojelo slovo d" rijeci "doza": "u projektu kad se izbrise nesto, onda je to izbrisano, samo ga undo ili history mogu vratiti; cemu i po kojoj logici uzimati staru izbrisanu, a ne koristiti svjezu izvornu"). Nalaz (log i baza projekta "nogometni kamp", samo citanje): blok 4 scenarija nastao je jucer iz izjave koja je zatim obrisana i drzao je jucerasnji rez 2243-2295 (napravljen prije pravila tisine; glas rijeci "doza" pocinje na 2293). Pravilo nasljednika uvedeno jutros dalo je taj blok novoj izjavi, pa je nova izjava u Scriptu imala stare rezove umjesto svjezeg raspona iz klipa. Pravilo nasljednika je UKLONJENO: pravilo u 3a (Izjave) prepisano ("Obrisano je obrisano"); iz koda uklonjeni `qnc_virtual_shots::heirs`, `qnc-script` `with_heirs`, `Block::played` i primjena u cue sheetu (`tools/qnc-export`). Izjava napravljena ponovo ceka kao nova i u Script ulazi svjeza; blok nastao iz obrisane izjave pise da je izjava obrisana. Test `a_statement_made_again_is_new_and_takes_nothing_of_the_deleted_one` (zamjenjuje test nasljednika); testovi (release) `qnc-script` (19), `qnc-script-db` (26), `qnc-virtual-shots` (14), `cargo check` `qnc-export`. Nije izvedeno: brisanje izjave ne brise blok scenarija koji je iz nje nastao (blok ostaje s natpisom); blok 4 projekta "nogometni kamp" nije diran. Uzivo nije provjereno.
Izvedeno 2026-11-30 (korisnik: "da, napravi da brisanje izjave brise i blok"): pravilo u 3a (Izjave, "Obrisano je obrisano") dopunjeno. Brisanje izjave u poolu (AI Media Assist) brise i sve blokove scenarija koji su iz nje nastali, jednim korakom Unda scenarija (`qnc-script-db` `Operation::RemoveOfStatement`, `follow_statements`). Undo izjava (Backspace na panelu Izjave) koji izjavu vrati, vraca i njezine blokove s mjestom, tekstom i rezovima, ali samo kad je njihovo brisanje zadnji korak scenarija (`Operation::ReturnOfStatement`, `undo::return_of`: gleda zadnji korak Unda scenarija); ako je scenarij u meduvremenu mijenjan, blokove vraca Undo scenarija ili povijest projekta (Ctrl+Shift+H). Redo koji izjavu opet obrise, brise i blokove. Scenarij prati izjave kroz citac poola: `qnc-virtual-shots` `PoolShotsReader::followed_by`, `Follower`, `went_and_came` (nakon brisanja i nakon svakog koraka Unda javlja koje su izjave otisle i koje su se vratile); `qnc-editorial-application` ga tako slaze (nova ovisnost `qnc-script-db`). Brisanje izjave i brisanje blokova su dva upisa (dva modula): ako drugi ne uspije, blok ostaje s natpisom da je izjava obrisana (zapis na stderr). Baza kartice nema scenarij, pa se tamo nista ne prati. Snimke glasa bloka se, kao i kod brisanja bloka, ne vracaju Undom. Testovi (release): `qnc-script-db` (27, novi `the_blocks_of_a_deleted_statement_leave_with_it_and_return_only_as_the_last_step`), `qnc-virtual-shots` (15, novi `the_statements_that_went_and_the_ones_that_came_are_told_apart`), `qnc-script`, `qnc-editorial-application`; conformance 15 kao prije (`qnc-editorial-application` 517 redaka, granica 495, prekoracena i prije). Put kroz citac poola (nit koja nakon brisanja zove scenarij) nema test. Blokovi izjava obrisanih prije ove izmjene ostaju (blok 4 projekta "nogometni kamp" nije diran). Uzivo nije provjereno.
Izmjena 2026-12-01 (korisnik, slika AI Media Assista s prozorom "Zaglavlje priloga": "ovo nisi sredio... nakon ai prijepisa nisi zatvorio ingest-wizard u pozadinu i pokrenuo Media assist, a u pozadini nastavio AI obradu i dao indikaciju obrade u media assistu... to je bilo tako, ali si u prepisivanjima izgubio"; zatim: "projekt obrazac ne bi trebao biti samostalni program vec overlay Skripta"). Nalaz iz loga danasnjeg ingesta (kartica U:, 104 klipa, samo citanje): kopija gotova 21:53:27, izbacivanje kartice odbijeno ("the disk was not opened (5)"), AI Media Assist otvoren 21:53:29, prijepis gotov 21:54:10, sve gotovo 21:59:22. Prozor Wizarda se zatvara samo kad kartica izade; kako nije izasla, ostao je otvoren, a na kraju je dosao ISPRED Media Assista (pravilo od 13. 11.) i radio jos u 22:15. Pokazatelj rada u zaglavlju forme (`qnc-work-info`, cip "Rad u pozadini") nije izgubljen u kodu; greske citanja napretka u logu nema. Pravila upisana u 3a (Ingest, tray, AI; Odluke 2026-11-29). (1) `apps/qnc-ai-card-ingest`: u Breaking newsu forma se otvara kad je kartica kopirana I prijepis gotov (`qnc-work-progress` `Progress::heard`; zamjenjuje "cim je kartica kopirana" od 18. 11.), prozor Wizarda se tada minimizira; s izbacenom karticom zatvara se kao prije, ali ne prije nego je forma otvorena (`close_due`); kad je sve gotovo a forma je otvorena, prozor se zatvara i ne dolazi naprijed (baza bez naziva tada dobiva naziv po kameri i vremenu bez pitanja). (2) Obrazac zaglavlja priloga je opet overlay MA Scripta (zamjenjuje zaseban program od 27. 11.): `qnc-story-header` `asking_on_base` (pita sam samo kad je procitani projekt baza kartice; `HeaderView.needed`), `qnc-script` ga tako drzi u formi koja radi samo s tekstom, `qnc-script-writer-panel` crta overlay (Odustani nad bazom zatvara MA Script), `qnc-ai-open` `go_to_script` bez korisnikove price na bazi otvara MA Script. Program `apps/qnc-story-header-form` vise nitko ne otvara (nije obrisan; prozor mu je sada velicine obrasca, `overlay_size`). Usput nadeno, NIJE rijeseno: danasnji ingest prepisivao je Parakeetom (120 poziva), FastConformer samo 12; zasto baza nije dobila hrvatski motor nisam utvrdio. Poruka da kartica nije izbacena ostaje u minimiziranom prozoru. Testovi (release) `qnc-story-header`, `qnc-script` (19), `qnc-script-writer-panel`, `qnc-work-progress`; novog testa nema; conformance 15 kao prije. Uzivo nije provjereno.
Ispravak 2026-12-01 (korisnik: "nisam te to trazio.. trazio sam da se nakon zavrsetka AI prijepisa wizard zatvori.. ostale poslove preuzima pozadinski radnik (sve od pocetka trebaju raditi radnici... forma ne radi nista, ona je samo UI"; zamjenjuje minimiziranje iz prethodnog zapisa): pravilo u 3a prepisano. Prozor Wizarda (`apps/qnc-ai-card-ingest`) se ZATVARA kad je kartica kopirana i prijepis gotov, u svakom nacinu rada i bez obzira je li kartica izbacena; u Breaking newsu prije toga otvara formu. Indeks kartice baze pise se pri tom zatvaranju (prije tek kad je sve gotovo). Ostalo radi pozadinski radnik. NIJE izvedeno: Select kartice i pokretanje uvoza i dalje pokrece proces prozora Wizarda (kocka `qnc-card-ingest`, bez crtanja, ali u tom procesu), ne radnik; ako se prozor zatvori rucno prije kraja Selecta, nitko ga ne dovrsi. Poruka da kartica nije izbacena vise se ne vidi (samo u logu). Novog testa nema. Uzivo nije provjereno.
Izvedeno 2026-12-01 (korisnik: "ni jedna forma ne smije raditi nista, one su samo UI.. mozda jednom montazu preuzme AI iz prompta"; "mijesas ingest i ingest-wizard, ingest wizard nema select i uvezi, kod njega sve ide automatski"; "da, kreni"): pravilo u 3a (Ingest, tray, AI). Automatski posao Wizarda izasao je iz procesa njegova prozora. Novi program bez prozora `tools/qnc-card-ingest-run` (jedan po bazi i izvoru; `--card`, `--folder-uri`, `--folder-label`, `--goes-on`, baza iz `QNC_WORK_PROJECT`), a posao je u kocki `qnc-card-ingest` `run` (`RunAsk`): citanje kartice u bazu i predaja klipova uvozu (postojeci `CardIngest`), izbacivanje kartice (`out.rs`, preseljeno iz programa prozora), a kad su klipovi kopirani i prepisani forma Breaking newsa, indeks kartice i znak prozoru (`ready_signal`); tada program zavrsava, ostalo radi pozadinski radnik. Pokrece ga tray uz prozor (`apps/qnc-ai-tray` `open_window`, drzi ga u svom poslu), Ingest forma i zaglavlje price (`qnc-ai-open` `run_card_ingest`, `open_card_ingest`), a za direktorij izabran u prozoru sam prozor nakon izbora (to je jedino sto prozor jos pokrece). Prozor Wizarda (`apps/qnc-ai-card-ingest`) samo prikazuje: `qnc_card_ingest::Viewer` (napredak baze i kartica, samo citanje), naziv baze, X funkcije, Odustani (znak programu `cancel_signal`, on izbacuje karticu), preglednik direktorija; zatvara se na znak programa, a prozor otvoren kad programa vise nema zatvara se minutu nakon sto je sve gotovo. Zamjenjuje zatvaranje iz prethodnog zapisa (prozor je sam odlucivao). Vise se ne vidi u prozoru: poruka je li kartica izbacena i obavijest od 10 s (ostaje u logu); prozor vise ne dolazi naprijed na kraju. Nije izvedeno: druge forme nisu pregledane po ovom pravilu; direktorij izabran dok kartica jos radi ceka da baza dobije klipove kartice, a dva programa tada rade u istoj bazi. Testovi (release) `qnc-card-ingest`, `qnc-ai-open`, `qnc-ai-card-ingest`; novog testa nema; conformance 15 kao prije. Uzivo NIJE provjereno (treba kartica): prije prve prave kartice tray treba ponovno pokrenuti.
Pravilo 2026-12-01 (korisnik: "forma moze imati dugmad i prikaz poruka, dugme samo poziva neki keyboard shortcut, ali nema procesa.. forma moze prikazivati i sluziti kao remote kontroler, ali sve rade workeri"): upisano u 3a. Tray izgraden s pokretanjem `qnc-card-ingest-run` (korisnik je izasao iz traya). Protiv pravila jos stoji: prozor Wizarda sam pokrece program za direktorij izabran u njegovu pregledniku; ostale forme nisu pregledane.
Popravak 2026-12-01 (korisnik: "Idi na Skript forma bljeska, pojavljuje se i nestaje vise puta"; "bljeska ti zato sto pozivas formu, a forma poziva svoj overlay... tu trebas trik za otvaranje, koga pozivati i kako"): "Idi na Script" nad bazom bez korisnikove price otvara MA Script s oznakom da je otvoren radi zaglavlja (`QNC_STORY_HEADER=1`, `qnc-story-header` `ASK_ENV`, `StoryHeader::of_script`). Dok se zaglavlje pita (od prve slike, dok se cita, dok je obrazac otvoren nad bazom i dok se projekt pravi) Script ispod obrasca crta samo pozadinu (`HeaderView.alone`, `qnc-script-writer-panel`), pa se forma ne pojavljuje pa nestaje oko svog overlaya; forma se prvi put vidi tek na napravljenom projektu. Uz to forma koja na trenutak nema projekt zadrzava obrazac kakav jest, a svako citanje projekta ide u log (`story-header reads`). Proba Wizarda istog dana (log): program bez prozora procitao je karticu, nakon kopije i prijepisa otvorio AI Media Assist i upisao indeks kartice, prozor se zatvorio na njegov znak; izbacivanje kartice odbijeno ("the disk was not opened (5)"), neistrazeno. Novog testa nema. Uzivo nije provjereno.
Popravak 2026-12-02 (korisnik: "otvaranje media assista dugo je trajalo"; log: tray pokrenut 13:00:57, prvi pogled na diskove tek 13:01:19, forma otvorena 13:01:20 i sama krenula za 0,5 s): tray je 21 s stajao u prvom pogledu na diskove, pa je klik u izborniku cekao. Uzrok: slovo `U:` mapirano je na dijeljenu mapu mreznog citaca (`\192.168.55.1\kartica`, stanje "Reconnecting"), a popis diskova (`qnc-source-volumes` `mounted`) je za svako slovo pitao sustav i cekao mrezni timeout. Sada se slovo mapirano na mrezu nikad ne ceka: cita ga vlastita nit svake 2 s (`NETWORK_EVERY`), popis odmah daje zadnje sto je nasla, a prvi put joj daje do 300 ms (`NETWORK_FIRST_WAIT`); vrsta diska se cita bez mreze (`GetDriveTypeW`). Vrijedi za tray, Ingest i sve koji citaju diskove. Test `listing_the_disks_never_waits_for_the_network` (na ovom racunalu, s `U:` koji ne odgovara: 0,3 s); testovi (release) `qnc-source-volumes` (4). Uzivo nije provjereno.
Smjer 2026-12-02 (korisnik: "bit reorganizacije je sve svesti na jednu formu koja mijenja izgled... graditi cijelu app na principu segment filozofije koju imamo u Story"; "svaki off jedan segment, svaka izjava jedan segment"; "kad se odabere neki segment... expand, sve ispred njega i iza njega se pretvara samo u liniju visine jednog reda teksta; klikom na te linije otvorena se zatvara, a kliknuta expandira"; "linije uvijek vidljive, jedan zapis segmenta"; "svakom segmentu mogli bi pridruziti vise vremenskih crta kao sto ima Pro Tools"; "sve ostaje u rustu"; "forme su samo UI... kompletan kod mora biti u radnicima i procesnim skriptama"): upisano u 3a kao "Jedna forma, segmenti". Mjerenje prije toga (gruba pretraga izvora): 105 od 410 kocki crta (oko 28 000 od 198 000 redaka), programi formi imaju po 27 redaka, a od kocki koje crtaju samo 5 uz to cita datoteke ili pokrece niti i procese (`qnc-desktop`, `qnc-form-look`, `qnc-program-output`, `qnc-tray-settings-view`, `qnc-user-settings-view`); rad forme se ipak izvrsava u procesu njezina prozora. Skica prozora pokazana je korisniku u razgovoru. Otvoreno: koje vremenske crte ima OFF, a koje izjava; je li u otvorenom segmentu sve odjednom na ekranu ili se prikaz bira; sto biva s verzijama S-Storyja; kako postojeci projekti (blokovi scenarija i segmenti price) prelaze u jedan zapis; odakle se krece. Nista nije izvedeno.
Dopuna smjera 2026-12-02 (korisnik: "dodaj glazbu i titl, ostale crte su dobre, dodao bi posebne crte za nivoe tona, i neke druge... i mogucnost dodavanja buducih kocki... template koji imamo u postavkama i dalje bi trebao biti okosnica, s tim da bi u njega inkorporirali i postavke koje cemo dodati"): u 3a "Jedna forma, segmenti" upisane crte segmenta (Tekst, V1, V2, A1, A2, Glazba, Grafika, Titl, razina tona kao vlastita crta), crta kao kocka i predlozak projekta kao okosnica. Poruka korisnika je prekinuta ("tako da korisnik"), nastavak nije upisan. Koje su "neke druge" crte nije receno. Nista nije izvedeno.
Dopuna smjera 2026-12-02 (korisnik, nastavak prekinute poruke: "tako da korisnik moze postaviti sebi potrebne opcije trajno u template"): upisano u 3a "Jedna forma, segmenti". Nista nije izvedeno.
Smjer 2026-12-04 (korisnik: "uz aplikaciju se moze isporuciti demo projekt, pa ga korisnik da se upozna moze pokrenuti na pocetku... taj projekt moze biti prilog koji objasnjava kako se sa aplikacijom radi"; "da, upisi pravilo i napisi scenarij demo priloga"): upisano u 3a "Demo projekt"; scenarij demo priloga je `docs/demo-prilog.md` (osam segmenata uz najavu i odjavu, svaki uci jedan korak i ima zadatak; popis izvornog materijala koji treba snimiti). U HTML skicama formi (`docs/uzori/`, nisu u gitu) uklonjeni su "Tipke" i "Vrati primjer". Nista u aplikaciji nije izvedeno; materijal za demo nije snimljen.
Smjer 2026-12-04 (korisnik: "na istom prilogu mogu raditi paralelno sa dva racunala Novinar i montazer.. sve sto napravi novinar u Skriptu vidi i montazer, i obrnuto"; "history (undo-redo) vodit cemo po sistemu gita... s razlicitom bojom oznacen tekst"; "montaza priloga traje vremenski samo malo dulje od vremena koliko je potrebno novinaru da napise prilog"): upisano u 3a "Zajednicki rad na prilogu". Ispravljena je skica od istog dana u kojoj je otvoreni segment bio zajednicki svim formama (s dva racunala novinar bi pomicao montazeru prikaz): u skicama (`docs/uzori/`) svaki korisnik ima svoj otvoreni segment (zapis prisutnosti; Skript i Snimanje su novinarovi, Edit montazerov), segment u kojem je drugi korisnik ima tocku u njegovoj boji (novinar zelenkasto, montazer ljubicasto), u otvorenom tudem segmentu stoji traka "Montazer ureduje ovaj segment" i tekst OFF-a se ne ureduje, a Pregled pokazuje tko je gdje. Zatvorena forma pamti svoj segment, ali korisnik vise nije "u njemu". Povijest po gitu s bojama autora nije izvedena ni u skici. Nista u aplikaciji nije izvedeno.
Dopuna 2026-12-04 (korisnik: "Montazer moze voditi i snimanje OFF-a, ako novinar cita s papira.. aplikaciju trebamo postaviti tako da citaju zajednicku bazu (kamere) i zajednicku bazu projekta.. pristupaju joj preko posrednika, tako je vec radilo nas qnc-ai i qnc"): u 3a "Zajednicki rad na prilogu" dopisano da racunala citaju zajednicku bazu kartica i zajednicku bazu projekta kroz posrednika baze i da forma nije vezana uz ulogu. U skicama (`docs/uzori/`) korisnik vise ne ovisi o formi: u zaglavlju svake forme je oznaka korisnika (Novinar / Montazer, u njegovoj boji); u skici je "racunalo" kartica preglednika (uloga u sessionStorage, klik na oznaku je mijenja), pa dvije kartice mogu biti dva korisnika na istom prilogu. Snimanje pokazuje kad je drugi korisnik u istom OFF-u. Nista u aplikaciji nije izvedeno.
Izvedeno u skici 2026-12-04 (korisnik: "napravi povijest promjena s bojama autora u skici"): Skript i Edit (`docs/uzori/`) upisuju svaki upis priloga kao korak povijesti (autor, vrijeme, sto se promijenilo, stanje priloga nakon koraka); tipkanje istog autora u istom polju spaja se u jedan korak dok traje (60 s); playhead, oznake i tab izjave nisu promjena priloga. Prozor "Povijest promjena" (gumb u zaglavlju, Ctrl+Shift+H): koraci od najnovijeg s tockom i imenom autora u njegovoj boji, filtar "samo otvoreni segment", za izabrani korak izmjene teksta po rijecima (dodano u boji autora, obrisano crveno precrtano), "Vrati prilog na ovaj trenutak" (vracanje je novi korak, nista se ne brise). Snimke OFF-a jos nisu koraci povijesti. Nista u aplikaciji nije izvedeno.
Ispravak skice 2026-12-04 (korisnik: "u video montazi pokrivalice uvijek idu iznad V1"): u Skriptu i Editu (`docs/uzori/`) video trake stoje iznad V1 kao u programima za montazu (odozgo Titl, Grafika, V2 pokrivalice, V1), ton i tekst ispod (A1, Tekst, A2, Glazba); u Editu se trake premjestaju unutar svoje skupine. Usput ispravljeno: klasa redaka povijesti (`.hrow`) bila je ista kao klasa redaka u glavi trake, pa su nazivi otvorenih traka bili odrezani ("V..", "A.."); redak povijesti je sada `.hstep`.
Skica 2026-12-04 (korisnik: "imamo samo jedan Video trak, bez naziva V1.. on ce primati video od izjava. ako kliknemo na prosirenje tog on ce iznad sebe pokazati b-roll traku za pokrivalice, ako kliknemo na expand b-roll traka pokrivalica otvorit ce se grafika itd... samo kad nesto stvarno koristimo bit ce vidljivo"): u Skriptu i Editu (`docs/uzori/`) jedna video traka "Video" (slika izjava); strelica gore na njoj otvara iznad B-roll (pokrivalice), strelica na B-rollu Grafiku, na Grafici Titl; strelica dolje sakriva trake iznad. Traka sa sadrzajem vidi se uvijek (B-roll OFF-a s pokrivalicama), prazne ne zauzimaju mjesto. Sto je otvoreno pamti svaka forma za sebe. Nista u aplikaciji nije izvedeno.
Ispravak skice 2026-12-04 (korisnik: "nevalja ti navigacija za video... kad je video zatvoren onda je njegova visina 1 red.. kad kliknemo na taj jedan red, on se otvori u 3 reda.. ako kliknem u red iznad srednjeg reda otvara se B-roll u tri reda.. ako kliknem u najgornji red B-rolla otvara se grafika... ako kliknem u red ispod srednjeg reda tada se zatvara"; "isto napravi i za audio trake"): strelice za trake iznad uklonjene. Video: zatvoren 1 red, klik ga otvara u 3 reda; klik u gornji red otvorene trake otvara traku iznad (B-roll, Grafika, Titl); klik u donji red zatvara tu traku i one iznad. Ton zrcalno (trake idu prema dolje): A1 zatvoren 1 red, klik ga otvara; klik u donji red otvara traku ispod (A2, Glazba); klik u gornji red zatvara tu traku i one ispod. Natpis reda ("▴ B-roll", "▾ zatvori") vidi se pod misem. B-roll OFF-a je uvijek otvoren (ima pokrivalice). Tekst ostaje zasebna traka ispod tona; traka razine tona i dalje se otvara strelicom na traci tona. Provjereno nizom klikova u Skriptu i Editu (stanje i vidljive trake nakon svakog klika).
Ispravak skice 2026-12-04 (korisnik: "i traku razine otvori klikom u red"): strelica za traku razine uklonjena; klik u srednji red tonske trake (red s nazivom) otvara traku razine ispod nje, klik u naziv trake razine je zatvara. Provjereno klikovima u Skriptu i Editu (razina A1, razina A2, zatvaranje razine A1).
Skica 2026-12-04 (korisnik: "Snimke OFF-a dodaj u povijest promjena, prije toga u pregledu dodaj isti tip timeline koji koristimo u skriptu i editu... na taj nacin cemo standardizirati kod"): Pregled VIDEO (`docs/uzori/qnc-wizard-pregled.html`) vise nema Wrap redove od 20 s; svaki segment ima timeline istog tipa kao Skript i Edit (CSS timelinea preuzet iz Skripta): trake s nazivom lijevo (B-roll za OFF, Video, A1 govor, Tekst), ravnalo, filmstrip izjave, val (snimljeni OFF razinama snimke, izjava po rijecima s praznom crtom na pocetku rijeci) i rijeci. Snimanje OFF-a upisuje u povijest promjena snimljenu snimku, prednost i brisanje snimke (autor, vrijeme, OFF, rijeci), pa se vide u prozoru povijesti u Skriptu i Editu. Vracanje priloga na trenutak ne vraca snimke. Nista u aplikaciji nije izvedeno.
Ispravak skice 2026-12-04 (korisnik: "ne smijes pomicati timeline na nacin da pregazis monitor, a ispod imas slobodnog prostora"; "neka vracanje priloga vrati i snimke"): (1) raspored izjave u Skriptu i Editu: monitor (16:9) uzima visinu koju timeline ostavlja, najvise 81 % pola sirine; radni stol nikad nije visi od te visine, a prostor koji ostane ispod timelinea dobiju trake timelinea (manje listanja). Prije je monitor bio smanjen i kad timeline ima puno traka, a ispod je ostajala praznina. (2) Svaki korak povijesti pamti i snimke OFF-a; "Vrati prilog na ovaj trenutak" vraca prilog i snimke, i sam je korak povijesti ("vraceno na trenutak ... (prilog i snimke)"). Snimanje se osvjezi kad se snimke vrate iz druge forme. Provjereno: dvije snimke, vracanje na trenutak prve snimke ostavi jednu.
Skica 2026-12-04 (korisnik: "dodaj gumb Povijest i u Pregled i Snimanje, prije toga omoguci flex podjelu izmedu timeline i monitora, prijepisa, da korisnik moze postaviti svoje odnose velicina"): (1) u izjavi (Skript, Edit) izmedu monitora i prijepisa (gore) i timelinea (dolje) je razdjelnik: povlacenje mijenja visinu traka timelinea, monitor (16:9) uzima ostatak (do 62 % sirine); dvoklik vraca zadano; odnos pamti svaka forma za sebe. (2) Pregled i Snimanje imaju gumb Povijest (i Ctrl+Shift+H) s istim prozorom kao Skript i Edit (modul povijesti preuzet iz Skripta); vracanje iz njih vraca prilog i snimke i upisuje korak. Nista u aplikaciji nije izvedeno.
Skica 2026-12-04 (korisnik: "isto napravi i za OFF izmedu teksta i timelinea, svigdje dodaj flex"): razdjelnici u svim formama (`docs/uzori/`), svaki se povlaci misem, dvoklik vraca zadano, odnos pamti forma za sebe (raspored, ne prilog). Skript i Edit: OFF tekst (s pokrivalicama) : timeline (tekst nikad nizi od svog sadrzaja, ostatak ide timelineu); izjava sirina monitora : prijepis, u Skriptu i sirina dijelova izjave; monitor/prijepis : timeline (od prije). Snimanje: tekst za citanje : snimke i sirina desnog stupca. Provjereno snimkama (Edit OFF, Skript OFF, izjava sa sirim monitorom i dijelovima, Snimanje sa sirim desnim stupcem i visim snimkama).
Skica 2026-12-05 (korisnik: "kompletan dizajn mi djeluje mlitav, ne podsjeca na konkretnu broadcast aplikaciju kakav je bio nas QNC-AI... ne govorim o razmjestaju elemenata vec o konkretnoj cvrstoj aplikaciji"): sve cetiri forme (`docs/uzori/`) dobile su isti blok izgleda ("broadcast skin", na kraju stila svake forme, isti tekst): grafitna paleta QNC-AI-ja (bez plavog naglaska; jedina boja crvena za IN/OUT i snimanje), tvrdi rubovi (2 px ili 0), gumbi s reljefom i vidljivim pritiskom, izabrano je svijetlo polje s tamnim tekstom, paneli s trakom naslova i crnim razmakom izmedju njih, brojaci i timecode u crnim poljima kao na opremi, Segoe UI i Cascadia Mono, gusci retci, trake vremenske osi odvojene crnim linijama, razdjelnici se uvijek vide. Raspored nije mijenjan. Provjereno snimkama sve cetiri forme.
Skica 2026-12-08 (korisnik: "idemo mijenjati dizajn, najprije OFF-a... tekst je ujedno i timeline, koji ima vise izgleda: tekst, (audio-wave)+(text)+(prijedlog pokrivalica)+(pokrivalice)"; "novinar najprije pise tekst, tome se prema zadanoj brzini citanja dodaje timeline; ispod timelinea novinar dodaje prijedloge za pokrivalice; kad urednik potvrdi tekst, novinar cita OFF, izabrani OFF se polaze na timeline automatski; dodavanjem prijedloga dodaje se video trak i A2 kanal; kad su procitani svi OFF-ovi prosiruje se timeline za stvarno postavljanje pokrivalica"): u Skriptu (`docs/uzori/qnc-wizard-script.html`) otvoreni OFF je jedan panel u kojem je tekst ujedno timeline. Novinar pise u samom tekstu; svaki redak teksta je redak vremena: iznad rijeci crta vremena (sekunde po brzini citanja, oznaka "procjena"), ispod rijeci prijedlog pokrivalice za svaki dio izmedju M markera (klik otvara izbor pojmova iz analize kadrova ili slobodnu zelju). Prvi prijedlog dodaje ispod njega traku B-roll i A2. Kad je OFF procitan, izabrana snimka iz Snimanja sama legne: iznad rijeci je val A1, vremena su snimljena, a tekst se vise ne ureduje. Kad su procitani svi OFF-ovi, B-roll pokazuje kadrove po prijedlogu, a ispod panela otvara se timeline za stvarno postavljanje pokrivalica. Stanje OFF-a (pise se, kod urednika, odobreno, procitan) i popis slojeva su u zaglavlju panela. Raniji panel teksta, zajednicki izbornik pokrivalica i timeline ispod teksta za OFF su uklonjeni (najava i odjava ostaju kakve jesu). Edit i Pregled jos nisu promijenjeni. Provjereno snimkama: OFF koji se pise (s prijedlozima i bez njih) i OFF kad su svi procitani.
Ispravak skice 2026-12-08 (korisnik: "malo drugacije... ne postoji timeline na vrhu, tekst moze biti u wrap nacinu, TC je linija ispod teksta, to je ujedno timeline"; "kada novinar posalje tekst na pregled, i dok ceka odgovor moze slagati redoslijed pokrivalica, odnosno kontrolirati IN tocke pokrivalica, da bi kad procita OFF mogao dok preslusava OFF postavljati markere, a pokrivalice bi se postavljale po redoslijedu kojim ih je slozio, a markeri bi odredivali trajanje (modificirana postojeca opcija iz QNC Sync/B-roll)"): zamjenjuje prethodni zapis istog dana. OFF u Skriptu (`docs/uzori/qnc-wizard-script.html`): tekst tece u retcima (wrap), ispod svakog retka je crta TC-a i ona je timeline (prije citanja procjena po brzini citanja, poslije snimljeno vrijeme); crte vremena na vrhu i prijedloga ispod rijeci vise nema. Kad je tekst poslan uredniku, ispod panela je "Redoslijed pokrivalica": kartice (pojam iz analize kadrova, slika na IN tocki, TC IN) se povlace u redoslijed, ‹ › pomicu IN (pola sekunde, sa Shiftom jednu sliku), x ih uklanja, "+ Pokrivalica" dodaje. Kad je OFF procitan, izmedju teksta i TC-a je val A1; Preslusaj (Space) pusta playhead, tipka M (ili gumb Marker) stavlja marker gdje pocinje sljedeca pokrivalica, Backspace brise zadnji, klik na marker ga uzima (strelice ga micu, Delete brise, Enter ili Esc ga pustaju), klik na TC stavlja playhead. Ispod TC-a pokrivalice se slazu redom kako su slozene, trajanje svake odredjuju markeri (vidi se i na kartici), ispod njih traka A2; kad je markera vise nego pokrivalica, to pise u naslovu redoslijeda. M markeri u tekstu i timeline ispod panela za OFF su uklonjeni. Edit i Pregled jos nisu promijenjeni. Provjereno snimkama: OFF kod urednika sa slozenim redoslijedom, procitan OFF s markerima i playheadom, dugi tekst u dva retka.
Ispravak skice 2026-12-08 (korisnik: "brojcanu vrijednost TC postavi: ispred TC trake pocetni TC, iza zavrsni TC, kao oznake kad pisemo broj redova"; "ako ima vise redova, na pocetku se prepisuje zavrsni TC iz prethodnog reda"; "unutar TC trake novinar tekstualno zapisuje pokrivalice koje bi zelio, odvaja ih samo zarezom, to ce sluziti kao filter za pretragu pokrivalica"; "donji panel s posterima pokrivalica ostaje, ali u collapse stanju"; "lijevo vertikalni collapsable panel na kojem prikazujemo pocetne TC wrap redova, u sredini novinar pise, svaku liniju koju pise prati timeline u kojoj novinar upisuje pojmove pokrivalica"): OFF u Skriptu (`docs/uzori/qnc-wizard-script.html`): lijevo je sklopiv stupac s pocetnim TC-om svakog retka (pocetni TC retka je zavrsni TC prethodnog), u sredini novinar pise tekst u retcima, ispod svakog retka je traka TC-a u koju upisuje pojmove pokrivalica odvojene zarezom (spremaju se uz redak, `rowAsk`), iza trake je zavrsni TC retka; brojeva sekundi unutar trake vise nema (ostale su tihe oznake). Panel "Redoslijed pokrivalica" s posterima je zatvoren, vidi se samo traka za otvaranje (otvoren ili zatvoren i sirinu stupca TC-a pamti forma). Val, markeri i pokrivalice procitanog OFF-a ostali su kao prije, iznad i ispod trake TC-a. Pojmovi iz trake jos ne filtriraju pretragu pokrivalica. Provjereno snimkama: OFF koji se pise (dva retka s pojmovima) i procitan OFF.
Dopuna skice 2026-12-08 (korisnik: "zavrsni TC neka takoder bude u vertikalnom collapsable panelu, kako bi izgled forme bio uredan"; "Edit formu trenutno necemo dirati, rijesit cemo najprije Skript"): u OFF-u Skripta zavrsni TC svakog retka je u desnom sklopivom stupcu (zrcalno lijevom stupcu pocetnih TC-ova), u visini trake TC-a tog retka; svaki stupac se sklapa svojim gumbom, a forma pamti koji je sklopljen. Edit se ne mijenja dok Skript nije gotov. Provjereno snimkama: OFF koji se pise i procitan OFF.
Dopuna skice 2026-12-08 (korisnik: "u newsu rijetko se koriste kadrovi kraci od 3 sekunde"): redak teksta OFF-a u Skriptu ima fiksnu sirinu u znakovima, zadano 45 (oko 3 s citanja, otprilike jedan kadar), pa su retci podjednako dugi u vremenu; sirina se mijenja u zaglavlju OFF-a ("redak 45 zn. ≈ 2,9 s", trajanje retka racuna se iz brzine citanja ili snimke) i forma je pamti. Stupci TC-a ostaju na rubovima. Provjereno snimkama: OFF koji se pise (sest redaka) i procitan OFF.
Ispravak skice 2026-12-08 (korisnik, slika: redak od 45 znakova trajao je 2 s 18 slika; "mislim da 3 sekunde moze biti defaultna postavka, ali da se treba moci mijenjati"): duljina retka OFF-a zadaje se u sekundama (zadano 3 s, korak 0,5 s, od 1 do 10), ne u znakovima; uz nju pise koliko je to otprilike znakova. Sirina stupca racuna se iz brzine citanja (ili snimke) i sama se ispravlja dok prosjecni puni redak ne traje koliko je zadano; redak zavrsava na rijeci, pa pojedini redak traje priblizno (na primjeru 2,8 do 3,5 s). Popravljeno usput: zadnji redak ostajao je bez TC-a i trake kad bi se pojavila traka za listanje (tekst se nakon crtanja ponovno prelomio); izabrani segment u traci Prilog i izabrani gumbi pod misem vise ne postaju tamni i necitljivi (isti blok izgleda u sve cetiri forme). Provjereno snimkama: OFF od pet redaka i procitan OFF.
Izmjena skice 2026-12-08 (korisnik: "novinar Enterom prelazi u novi red, ili spaja dva reda, ureduje tekst kao tekst, to treba slijediti timeline i TC; zadana duljina trajanja je nelogicna jer negdje presijeca rijec; aplikacija treba mjeriti vremensku duljinu reda i na osnovu toga otvarati mogucnost jedne ili vise pokrivalica po redu (ono sto bi htio novinar); pokrivalice se u konacnici mogu protezati na vise redova"): zamjenjuje zadanu duljinu retka (sekunde i znakovi). OFF u Skriptu: retke odreduje novinar, Enter pocinje novi redak, Backspace na pocetku retka ga spaja s prethodnim; tekst se ureduje kao tekst (dug redak se na ekranu prelama, i dalje je jedan redak). Ispod svakog retka je traka TC-a, timeline tog retka od pocetnog do zavrsnog TC-a (vrijeme linearno po traci); TC-ovi su u lijevom i desnom sklopivom stupcu. Aplikacija mjeri koliko redak traje i nudi po jedno mjesto za pokrivalicu na svake 3 s retka: gumb + dodaje mjesto, - ga uklanja, svako mjesto pokazuje svoje trajanje i u njega novinar upisuje pojmove odvojene zarezom. Gumb ↴ nastavlja zadnju pokrivalicu retka u sljedeci redak (isto mjesto, isti pojmovi, u sljedecem retku oznaceno kao nastavak). Val, markeri i pokrivalice procitanog OFF-a crtaju se po istoj traci. Mjesta i nastavci vezani su uz redni broj retka. Provjereno snimkama: OFF s tri retka (prvi s dva mjesta, nastavak iz drugog u treci) i procitan OFF s cetiri retka.
Ispravak skice 2026-12-08 (korisnik, slika: "ovo je" je Enterom preseljeno iz gornjeg retka u novi redak; "trebao bi se ubaciti u red ispod, a ne stvarati novi red"): u OFF-u Skripta Enter usred retka ne pravi novi redak nego tekst iza kursora prebacuje na pocetak retka ispod (kursor ide za njim); Enter na kraju retka, u zadnjem retku ili Shift+Enter pravi novi redak. Backspace na pocetku retka i dalje spaja redak s prethodnim. Provjereno u pregledniku: Enter ispred "ovo je" premjestio je "ovo je" na pocetak sljedeceg retka, Enter na kraju zadnjeg retka dodao je novi redak.
Ispravak skice 2026-12-08 (korisnik, slika: "nesto ti nije dobro u izracunu duzina, usporedi prvi i treci red"): traka TC-a svakog retka OFF-a bila je razvucena preko cijele sirine, pa su redak od 4,5 s i redak od 3,1 s imali jednako dugu traku. Sada svi retci imaju isto mjerilo: najdulji redak ide do kraja stupca, ostali su dugi koliko traju (najmanje 160 tocaka, da se u traku moze pisati). Racun trajanja nije mijenjan: redak traje po broju slova uz stanku iza tocke, upitnika i usklicnika (oko 0,3 s) i zareza (oko 0,15 s); zato prvi redak ("...ljudi.") traje 4,5 s, a treci, podjednako dug ("...ljudi,"), 4,2 s. Provjereno snimkom s korisnikovim tekstom (sedam redaka).
Izmjena skice 2026-12-08 (korisnik: "izbaci centralno ogranicenje duljine i dugme nastavlja se u sljedecem redu; tekst mora moci biti upravljiv u svim smjerovima; Enter u nove redove prebacuje, Backspace vraca u prethodne"): tekst OFF-a u Skriptu ide do stupca zavrsnih TC-ova (nema vise ogranicenja sirine od 900 tocaka), najdulji redak ima traku do kraja; gumb ↴ (nastavak pokrivalice u sljedeci redak) i nastavci su uklonjeni. Gumbi + i - stoje odmah iza trake retka. Tekst se ureduje kao tekst: strelice u svim smjerovima, Enter usred retka prebacuje ostatak u redak ispod (na kraju retka pravi novi redak), Backspace na pocetku retka spaja ga s prethodnim. Provjereno snimkom s korisnikovim tekstom (prvi redak od 11,8 s preko cijele sirine).
Izmjena skice 2026-12-08 (korisnik, slika: Backspaceom spojeni retci, "prvi red izgubio svoj timeline, ali nije ni vazno, mozda je jednostavnije da sam tekst bude timeline, nije potrebna linija ispod, samo bi prored teksta ili font trebao biti malo veci"): u OFF-u Skripta tekst je timeline: traka TC-a ispod retka, upis pojmova pokrivalica u nju, mjesta za pokrivalice i gumbi + i - su uklonjeni. Font teksta je 19 tocaka, prored 34, izmedju redaka mali razmak. Pocetni TC retka stoji u lijevom stupcu uz prvi redak teksta, zavrsni u desnom uz zadnji (dug redak se prelama). Backspace na pocetku retka i Delete na kraju retka spajaju retke s razmakom izmedju (prije su se rijeci slijepile, npr. "ljudi,jer"). Kad je OFF procitan, ispod retka su i dalje val, markeri i pokrivalice. Pojmovi pokrivalica upisani ranije ostaju spremljeni, ali se vise ne vide. Provjereno snimkama: OFF koji se pise (pet redaka, prvi se prelama) i procitan OFF.
Dopuna skice 2026-12-08 (korisnik: "dodaj opciju izbora velicine fonta"; "font+/-"): zaglavlje OFF-a u Skriptu ima A- i A+ s velicinom slova izmedju njih (15, 17, 19, 21, 24, 28, 32; zadano 19); prored ide uz velicinu (1,8 puta), TC-ovi u stupcima prate retke. Velicinu pamti forma. Provjereno snimkom (velicina 24).
Ispravak skice 2026-12-08 (korisnik: "- A +"): kontrola velicine slova u zaglavlju OFF-a je "- A +" (gumb manje, slovo A, gumb vece); broj velicine vise ne stoji uz nju nego u opisu slova A.
Izvedeno u skici 2026-12-08 (korisnik: "ovo neka bude Text tab; sljedeci tab mogao bi biti TTS, koji cita brzinom koju je pokupio iz mjerenja koje je napravio novinar (jer ima okruzenja gdje novinar zbog okoline ne smije citati naglas), kako bi omogucio novinaru da postavlja markere za pokrivalice (Enter ili neki drugi shortcut ili misem, klik marker); na taj nacin bi slozio duljine buducih pokrivalica"): OFF u Skriptu ima tabove Tekst (pisanje, dosadasnji prikaz) i TTS. TTS: racunalo cita tekst OFF-a (glas preglednika na hrvatskom, `speechSynthesis`) brzinom novinara iz Snimanja (inace zadanom), rijec koja se cita je osvijetljena, uz nju TC; Space cita i pauzira, Enter ili M stavlja marker na mjesto citanja, klik na rijec stavlja marker ispred nje, klik na marker ga brise, Backspace brise zadnji, Esc zaustavlja. Markeri dijele tekst na dijelove (broj dijela uz prvu rijec, podvucene rijeci izmjenicno svjetlije i tamnije), a ispod teksta su "Duljine pokrivalica" u sekundama. Marker se pamti uz rijec (`tcuts`: rijec i udio u njoj), pa kad je OFF procitan, a novinar jos nije postavio svoje markere, isti markeri vrijede na snimci. Bez hrvatskog glasa cita se samo oznakom (bez zvuka). Velicina slova (- A +) vrijedi i za TTS. Provjereno snimkom (dva markera, tri duljine); glas nije provjeren.
Izmjena skice 2026-12-08 (korisnik: "M marker ili Enter trebao bi tekst prebacivati u naredni red"): u TTS tabu OFF-a marker (Enter, M ili klik na rijec) prelama tekst: od te rijeci tekst prelazi u redak ispod, isto kao Enter usred retka u tabu Tekst (ostatak ide na pocetak sljedeceg retka, u zadnjem retku nastaje novi). Redak je tako jedna pokrivalica: svaki redak u TTS-u ima broj i trajanje, ispod je popis duljina pokrivalica. Marker tipkom pada na granicu rijeci (prije ili poslije rijeci koja se cita, sto je blize). Backspace (Ponisti marker) vraca tekst kakav je bio prije zadnjeg markera. Kad je OFF procitan, a novinar na snimci nije postavio svoje markere, granice redaka su granice pokrivalica. Zasebni markeri uz rijec (`tcuts`) iz prethodnog koraka su uklonjeni. Provjereno snimkom (dva markera: jedan tipkom na mjestu citanja, jedan klikom na rijec).
Izmjena skice 2026-12-08 (korisnik: "tekst i dalje mora ostati editable, trebamo moci pomicati markere... ako je tekst vec poredan po redovima, a zelimo samo dio teksta vratiti u prethodni red, trebamo naci koja je to komanda, a da je dosljedna; ako smo koristili Backspace na pocetku reda da cijeli red vratimo u prethodni, sto bi mogli za jednu ili vise rijeci"): TTS tab OFF-a u Skriptu ima isti tekst za uredivanje kao tab Tekst (retci, pocetni i zavrsni TC); rijec koja se cita oznacena je preko teksta, a ispod je popis duljina pokrivalica (redak je pokrivalica). Dok racunalo cita, Space pauzira, a Enter stavlja marker na mjesto citanja i kad je kursor u tekstu; dok ne cita, Enter je obican Enter. Marker (granica dva retka) se uzima kao svaki marker u aplikaciji: Ctrl+M s kursorom u retku uzima granicu s retkom iznad, ili desni klik na pocetni TC retka; uzeti marker je crven (crta uz redak, crveni TC). Dok je uzet: ← seli zadnju rijec retka iznad u ovaj redak, → seli prvu rijec ovog retka u redak iznad (po jednu rijec), Enter sprema, Esc vraca kakav je bio, Delete (ili Backspace) brise marker i spaja retke. Backspace na pocetku retka i dalje spaja cijeli redak s prethodnim. Isto vrijedi u tabu Tekst. Provjereno u pregledniku: ← i → (dva puta) pomaknuli su granicu za rijec, Esc vratio tekst, Delete spojio retke, marker na mjestu citanja i Ponisti marker; snimkom izgled uzetog markera.
Dopuna skice 2026-12-08 (korisnik: "ako se povecavaju ili smanjuju fontovi teksta, onda se i TC"): pocetni i zavrsni TC u stupcima OFF-a rastu i smanjuju se s velicinom slova teksta (oko 0,6 velicine teksta, najmanje 10), a stupci se siruju s njima; TC ostaje u visini svog retka. Provjereno snimkom (velicina 28).
Ispravak skice 2026-12-08 (korisnik: "neka budu iste velicine"): pocetni i zavrsni TC u stupcima OFF-a iste su velicine kao tekst (- A + mijenja oboje), stupci se siruju s njima. Provjereno snimkom (velicina 24).
Izmjena skice 2026-12-08 (korisnik: "zavrsni TC na kraju nije potreban, umjesto njega neka bude trajanje tog reda OFF-a"): desni sklopivi stupac OFF-a u Skriptu pokazuje trajanje retka u sekundama (npr. 4,5 s), poravnato desno, iste velicine kao tekst; zavrsnog TC-a vise nema. Lijevi stupac i dalje pokazuje pocetni TC retka. Provjereno snimkom.
Ispravak skice 2026-12-08 (korisnik: "trajanje treba biti u TC obliku"): trajanje retka u desnom stupcu OFF-a pise se kao TC (minute:sekunde:slike, npr. 00:04:12).
Izmjena skice 2026-12-08 (korisnik: "trebas razlikovati TXT koji novinar koristi za pisanje OFF-a i TXT s markerima; ono sto je novinar pisao ostaje kako je napisano, a TXT montaza je druga opcija, u biti drugacije formatiranje istog teksta; pamtimo tekst, pamtimo formatiranje teksta na Create obrascu i pamtimo formatiranje na Draft montaznom obrascu pokrivalica; stvarna montaza ce se raditi na osnovu wave-audio zapisa"): OFF u Skriptu ima tabove Pisanje i Draft montaza nad istim tekstom. Pisanje: tekst i retci kako ih novinar pise (`text`). Draft montaza: isti tekst slozen po pokrivalicama, vlastiti prijelomi (`draft`: indeksi rijeci kojima pocinje redak; dok ih nema, kao u Pisanju); redak je pokrivalica, uz njega pocetni TC i trajanje, ispod popis duljina, TTS cita tekst. U Draftu se ne tipka: Enter stavlja prijelom na kursor (ili, dok racunalo cita, na mjesto citanja), Backspace na pocetku retka i Delete na kraju brisu prijelom, uzeti marker (Ctrl+M, desni klik na TC) strelicama se seli po rijec; Ponisti marker vraca prethodne prijelome. Nista od toga ne mijenja tekst ni retke u Pisanju. Kad je OFF procitan, a na snimci nema markera, prijelomi Drafta su granice pokrivalica (stvarna montaza ide po valu snimke). Kad se u Pisanju promijeni broj rijeci, prijelomi Drafta ostaju na istim rednim brojevima rijeci. Provjereno u pregledniku: Enter u Draftu dodao je prijelom, tekst u Pisanju ostao isti, tipka slova nije promijenila tekst, Delete na uzetom markeru i Ponisti marker.
Izmjena skice 2026-12-08 (korisnik: "u TXT gdje novinar pise dodaj postavljanje markera, ali ne prebacuj u novi red, tu cemo ih samo oznaciti; u Draft montazi cemo ih prikazati svakog u novom redu; u TXT novinar moze preslusati s TTS i postaviti markere; Draft moze zadrzati sve svoje postojece funkcije, ali dobiva 3 vertikalne kolone za zeljene pokrivalice: u prvoj koloni u svakom redu dugme Dodaj i prostor za upis teksta (filter kao...); to dugme u drugoj koloni izlistava sve pojmove koje je pronasao alat za prepoznavanje sadrzaja kadrova; klikom na taj gumb u trecoj koloni izlistaju se posteri; klikom na poster na dnu ekrana u source timelineu se prikaze, korisnik moze plejati i odrediti IN/OUT ili samo IN; Dodaj pokrivalicu je dodaje u redak gdje je pokrenut proces; korisnik moze dodati jos pokrivalica u isti red"): OFF u Skriptu. Pisanje: TTS (Citaj, Marker) radi i ovdje; marker (Enter dok racunalo cita, gumb Marker, Ctrl+M na kursoru) ostaje u tekstu kao oznaka M ispred rijeci, retke ne prelama; klik na M ga brise; markeri ostaju uz svoje rijeci kad se tekst ureduje. Draft montaza: retci su odsjecci izmedju markera (bez markera kao retci Pisanja); zadrzane su sve dosadasnje radnje (Enter, Backspace, Delete, uzeti marker, TTS). Draft ima tri stupca: (1) uz svaki redak polje "kao..." (filter pojmova), Dodaj, zbroj pokrivalica prema trajanju retka i dodane pokrivalice (slika, pojam, trajanje ili "IN", x uklanja); (2) Pojmovi: pojmovi iz prepoznavanja sadrzaja kadrova za redak na kojem je pritisnut Dodaj, filtrirani upisom; (3) Kadrovi: posteri za izabrani pojam. Klik na poster otvara source timeline na dnu (filmstrip, IN, OUT, playhead): Space pusta, I i O postavljaju IN i OUT (OUT nije obavezan), strelice micu playhead, Enter ili "Dodaj pokrivalicu" je dodaje u redak, Esc odustaje. Pokrivalice su spremljene uz redak (pocetnu rijec retka). Provjereno u pregledniku: marker u Pisanju bez prijeloma, marker se pomaknuo s rijecju kad je tekst dopisan na pocetak, Draft s retkom po markeru, Dodaj, pojam, poster, OUT i Dodaj pokrivalicu; snimkom izgled Drafta sa sva tri stupca i source timelineom.
Ispravak skice 2026-12-08 (korisnik: "imaš dvostruki prikaz trajanja, u stupcu trajanja iza teksta i u stupcu iza dugmeta Dodaj"): u Draft montaži uz Dodaj više ne piše trajanje retka (ono je samo u desnom stupcu, kao TC); tamo stoji samo zbroj dodanih pokrivalica retka (Σ i TC), crven kad je dulji od retka, a bez pokrivalica ništa.
Ispravak skice 2026-12-08 (korisnik: "pojmove stavi u jednu vertikalnu kolonu"): u Draft montaži stupac Pojmovi je popis jedan ispod drugoga, svaki pojam preko cijele širine stupca s brojem kadrova desno.
Vraćeno 2026-12-08 (korisnik: "i dalje zbunjujuće, tri reda dugmadi jedan do drugoga, apsolutno nepregledno; morat ćemo se vratiti na dizajn prije podizanja dugmadi u gornju liniju"): poništena su dva zadnja koraka (traka OFF-a u retku segmenta i njezino sažimanje); OFF opet ima svoju traku iznad teksta kao u 0b0d3d0, s okomitim stupcem pojmova (a0e2238).
Ispravak skice 2026-12-08 (korisnik: "Odobreno čita se ne treba biti istaknuto"): stanje OFF-a u traci iznad teksta (piše se, kod urednika, odobreno · čita se, pročitan) je običan sivi tekst, bez svijetlog polja i okvira.
Ispravak skice 2026-12-08 (korisnik: "previše vrsta i veličina fontova; dugme Dodaj nije potrebno tako veliko, kolona za upis traženog pojma također; trebamo štedjeti prostor jer moramo dodati monitor za video kontrolu; na donjem dijelu je linija za redoslijed pokrivalica, tu bi se trebale slagati pokrivalice po redu, ovisno kojem redu teksta je pridružena"): u Draft montaži stupac uz tekst je uži (196 točaka, prije 300), polje "kao…" i Dodaj su niži i manjih slova (11), stupac Pojmovi 170, Kadrovi 280 (posteri se smanjuju s njim). Riječi u traci OFF-a desno (broj riječi, brzina, procjena) su istim slovima kao ostali natpisi, ne mono. Redoslijed pokrivalica na dnu slaže se sam iz pokrivalica dodanih u Draftu: po retku teksta, u retku redom dodavanja; kartica pokazuje redak (R1, R2...), ‹ › pomiču IN (s OUT-om, trajanje ostaje), x je uklanja; povlačenja i "+ Pokrivalica" tada nema. Taj redoslijed vrijedi i kad je OFF pročitan (pokrivalice se polažu po markerima).
Ispravak skice 2026-12-08 (korisnik: "pokrivalicama nisu potrebni podaci o timecodu, ujedno smanji postere"; "vidim da si izbacio timeline, vrati ga"): kartice redoslijeda pokrivalica nemaju TC IN-a (ostaju ‹ › za IN i trajanje), uže su (118 točaka); posteri u stupcu Kadrovi su u tri stupca, bez natpisa (ime klipa je u opisu), stupac je 250 točaka. Source timeline na dnu Draft montaže vidi se uvijek: dok kadar nije izabran prazan je, s uputom što treba napraviti.
Ispravak skice 2026-12-08 (korisnik: "nisi izbacio donji red gumba i teksta s pokrivalica, ostaje samo tekst"): kartica u redoslijedu pokrivalica ima samo sliku, broj, redak (R1...), x i naziv pojma; red s ‹ › i trajanjem je uklonjen (i u kartici koja se povlači).
Ispravak skice 2026-12-08 (korisnik: "nepotrebna je duljina trajanja pokrivalica ispod teksta OFF-a, a nije potrebna ni na kraju reda (u prozoru gdje se piše OFF treba ostati, ovdje ne treba); ovdje možemo staviti vertikalne tanke linije koje približno označavaju 1, 2, 3, 4 sekunde: 1 crvena, 2 žuta, 3 zelena, 4 plava; približni orijentir trajanja reda teksta"): u Draft montaži nema više reda "Duljine pokrivalica" ni desnog stupca trajanja retka (u Pisanju stupac ostaje). U tekstu svakog retka stoje tanke okomite crte gdje bi čitanje brzinom novinara bilo 1 s (crvena), 2 s (žuta), 3 s (zelena) i 4 s (plava) od početka retka; kraći redak ima samo crte koje stanu.
Ispravak skice 2026-12-08 (korisnik: "ovo je krivi način, ne traži se precizni nego orijentacijski prikaz; linija ide od vrha do dna kao playhead, ne isprekidana; može biti znatno tanja"): crte 1, 2, 3 i 4 s u Draft montaži su četiri neprekinute crte širine 1 točke od vrha do dna teksta, na istom mjestu za sve retke: od početka teksta koliko slova novinar prosječno pročita u toj sekundi (prosječna brzina OFF-a puta prosječna širina slova fonta). Ne prate riječi pojedinog retka.
Ispravak skice 2026-12-08 (korisnik: "neka bude fiksno 15 znakova u sekundi; ujedno skrati širinu teksta na ukupnu širinu 5 sekundi"): u Draft montaži crte 1-4 s stoje na 15, 30, 45 i 60 prosječnih slova fonta od početka retka (fiksno 15 znakova u sekundi s razmacima, ne po brzini OFF-a), a stupac teksta je širok 5 s (75 prosječnih slova), pa se dulji redak prelama. Stupci uz tekst (Dodaj, Pojmovi, Kadrovi) pomaknuti su ulijevo; desno ostaje prazan prostor (za monitor). Širina se mijenja s veličinom slova (- A +).
Ispravak skice 2026-12-08 (korisnik: "linije su predebele i prenaglašene, ne smiju vizualno smetati"): crte 1-4 s u Draft montaži su upola tanje i prigušene (30 % boje), samo tihi orijentir iza teksta.
Pravilo skice 2026-12-09 (korisnik: "ne možeš na jednoj aplikaciji imati više dimenzija za iste stvari; posteri moraju biti isti; ne možeš imati različite tipove fontova i veličine; samo naslovi i tekst na gumbima može biti veći, inače svi tekst fontovi moraju biti iste veličine; to su osnovna grafička pravila"): Skript ima jedno pravilo slova i postera (blok na kraju stila): jedna vrsta slova (Segoe UI, brojke iste širine, bez mono), sav tekst 12, naslovi (.cap) i tekst na gumbima i tabovima 13; iznimke su tekst OFF-a koji se piše s njegovim TC-ovima (- A +) i tri brojača gore desno. Svi posteri (Kadrovi, redoslijed pokrivalica) iste su veličine (112 točaka, 16:9); pokrivalica u retku Drafta je samo natpis, bez sličice. Snimanje, Edit i Pregled još nemaju to pravilo.
Ispravak skice 2026-12-09 (korisnik: "source timeline ne smije biti otvoren ako nije kliknut poster"): source timeline u Draft montaži opet se pokazuje tek kad se klikne poster u stupcu Kadrovi (prazan stalni timeline od 2026-12-08 je uklonjen).
Dopuna skice 2026-12-09 (korisnik: "i kad se klikne poster iz trake Redoslijeda pokrivalica isto se prikaže timeline"): klik na karticu u redoslijedu pokrivalica otvara njezin kadar u source timelineu Draft montaže s njezinim IN-om i OUT-om (kartica je istaknuta, redak i pojam su izabrani); gumb je tada Spremi i mijenja IN i OUT te pokrivalice (Enter), Odustani ne mijenja ništa. x na kartici i dalje samo briše.
