# Sublimacija: što QNC treba raditi

Jedan popis funkcija, od QNC_v5 preko QNC-a i QNC-AI-ja do HTML prototipa Skripta. Svaka funkcija je navedena jednom, na ekranu na kojem je korisnik treba. Napravljeno 26. 12. 2026. čitanjem koda; ništa nije pokretano.

Ovo je mjerilo za izgled: ekran je gotov kad na njemu ima mjesta za svaki redak njegova poglavlja.

**Danas** je stanje u QNC-AI-ju: *radi* (postoji i spojeno je), *dio* (djelomično, drukčije od dogovorenog ili postoji u kodu, a do njega se ne može doći), *nema*.
**Skica** je sadašnja HTML skica stil-2: *da*, *dio*, *drukčije*, *ne*. Prazno znači da se taj ekran još nije crtao.
**Odakle** kaže gdje rješenje postoji ili je dogovoreno. QNC je prva velika verzija u Rustu; ono što je iz nje, preneseno je u QNC-AI.

## 1. Zajedničko svim ekranima

### Prozor i kretanje

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Jedan prozor, koraci rada jedan do drugoga | klik ili tipka prebacuje korak; snimka, oznake i mjesto u priči ostaju | dio | v5, QNC, HTML | da |
| Uloge u naslovnoj traci | Novinar, Montažer, Urednik, Lektor, Online; svaka pamti svoj korak | nema | skica | da |
| Zasivljeno bez mreže | Urednik i Lektor traže mrežu redakcije, Online internet | nema | skica | da |
| Naziv otvorenog projekta uvijek na ekranu | klik vodi na projekt | dio | v5, HTML | da |
| Zatvori projekt | ništa ne briše; zatim se otvara drugi ili pravi novi | dio | v5, QNC | da |
| Vrijeme priloga | dopušteno, potrošeno, preostalo ili prekoračenje, u svakom koraku | dio | HTML | da |
| Redak s porukom | svaka radnja kaže što je napravila ili što joj nedostaje, s poveznicom na datoteku | radi | v5, QNC | ne |
| Donja traka: što slijedi i dodavanje | segmenti iza otvorenog; Najava, Off, Izjava, Stand-up, Odjava | dio | HTML | da |
| Rad u pozadini u zaglavlju | postotak; klik otvara trake po poslu | radi | QNC-AI | drukčije |
| Tri izgleda: tamni, meki, jaki kontrast | izbor se pamti | dio | v5, QNC | ne |
| Granice panela povlače se mišem | dvoklik vraća zadano, pamti se po ekranu | dio | HTML, QNC-AI | ne |
| Slika programa na vanjskom ekranu | cijeli HDMI ekran | dio | QNC | dio |
| Izbor panela | klik u panel ili tipka; dogovoreno F2 do F7 i Ctrl+Shift+strelice | dio | v5, QNC, QNC-AI | ne |

### Projekt i povijest

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Popis projekata | otvori, traži, obriši uz potvrdu; korisnik vidi svoje | radi | v5, QNC, QNC-AI | da |
| Novi projekt po nazivu priloga | naziv se pita jednom, pri prvom prelasku na Pisanje | radi | QNC-AI | da |
| Povratak na Izjave ne traži novi projekt | nova izjava ide u otvoreni projekt | radi | v5, QNC, HTML | da |
| Nova kartica ide u otvoreni projekt | danas u Breaking newsu aktivna postaje njezina baza | dio | QNC-AI | ne |
| Zaglavlje priloga | naziv, emisija, datum, trajanje, imena; Enter u sljedeće polje | radi | QNC-AI | da |
| Undo i Redo svega | Backspace i Shift+Backspace, svaka izmjena je korak | radi | QNC-AI (v5 samo pokrivalice) | dio |
| Undo izabranog objekta | vraća zadnju izmjenu baš tog objekta, bez obzira kad je bila | radi | QNC | ne |
| Povijest projekta | Ctrl+Shift+H: tko, kada, što; povratak na izabrani trenutak | radi | QNC-AI, HTML | ne |
| Razlika teksta u povijesti | dodano u boji autora, obrisano precrtano | nema | HTML | ne |
| Tko je u kojem segmentu, zaključavanje | dvoje ljudi na istom prilogu | nema | HTML | ne |
| Sve se samo sprema | bez gumba Spremi | radi | sve | ne |

## 2. Uvoz i tray

### Kartica

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Uvoz kreće sam kad se ubaci kartica | poznata kamera, bez pitanja | radi | QNC-pro, QNC-AI |  |
| Prozor uvoza | traka po poslu, gigabajti i klip koji se kopira u istom redu | radi | QNC-pro, QNC-AI |  |
| X uz svaki posao | zaustavlja samo njega, napravljeno ostaje | radi | QNC-pro, QNC-AI |  |
| Odustani od uvoza | pita želi li se djelomično zadržati ili obrisati | radi | QNC-pro, QNC-AI |  |
| Naziv, mjesto i opis baze | upisuje se u prozoru uvoza | radi | QNC-AI |  |
| Kartica koju program već zna | ne uvozi ponovno; s novim klipovima uzima samo nove | radi | QNC-pro, QNC-AI |  |
| Svaka kopija provjerena | usporedi se s karticom | radi | QNC-pro, QNC-AI |  |
| Kartica se sama izbaci | i Izbaci u trayu; upozorenje ako je izvađena prerano | radi | QNC-pro, QNC-AI |  |
| Rad s linkom bez kopiranja | po predlošku | radi | v5, QNC |  |
| Kopiranje originala u pozadini uz rad s linkom | postavka postoji, posao ne | dio | v5 |  |
| Redoslijed: posteri, zatim kopija, val, filmstrip, prijepis, AI | montaža može početi čim je prijepis gotov | radi | QNC-AI |  |
| Izjave se same otvore kad su klipovi kopirani i prepisani | Breaking news | radi | QNC-AI |  |
| Uvoz samo zvuka | mobitel, diktafon, glazba | nema | v5 |  |
| Evidencija kartica | koja, iz koje kamere, kada uvezena | nema | QNC-pro (plan) |  |

### Ručni uvoz i drugi izvori

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Izvor: Računalo, LAN, Internet, Baze | preglednik mapa, Odaberi, Odustani | dio | v5, QNC, QNC-AI |  |
| Pregled snimke prije uvoza | klik na karticu, monitor i timeline | radi | v5, QNC |  |
| Kvačice, Odaberi sve, Novi / Sve, Uvezi | uvozi samo označeno | radi | v5, QNC |  |
| Upozorenje kad klip ne odgovara postavkama projekta | kaže razlog i nudi rješenje | radi | QNC |  |
| Uvoz iz direktorija | iz traya | radi | QNC-AI |  |
| Incoming | klipovi s FTP-a kao kartica, automatski ili ručno | radi | v5, QNC-AI |  |
| Čitač kartica na mreži | dijeljena mapa kao kartica | radi | QNC-AI |  |
| Kartice drugih kamera bez izmjene programa | profil kamere je tekstualna datoteka | radi | QNC |  |

### Tray i baze

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Izbornik traya | stanje, projekti, zadnji projekt, postavke, izbaci, prekini, izlaz; stavke se biraju | radi | QNC-AI |  |
| Način rada traya | Breaking news, Story, mrežni uvoz | radi | QNC-pro, QNC-AI |  |
| Windows ne otvara svoj prozor za karticu | samo za poznate kamere | radi | QNC-pro, QNC-AI |  |
| Administracija baza i pretraga arhive | popis, brisanje, traženje kadrova po sadržaju | radi | QNC-AI |  |

## 3. Izjave

### Klipovi i slika

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Kartice klipova | slika, naziv, trajanje, točkice stanja; tabovi Sve i Prijepis | radi | v5, QNC, QNC-AI | da |
| Prve riječi klipa na kartici | zna se što je u klipu bez otvaranja | nema | HTML | ne |
| Klik otvara klip | monitor, prijepis i timeline odjednom | radi | sve | ne |
| Tipke po karticama | strelice biraju, Enter otvara, PageUp i PageDown | radi | v5, QNC | ne |
| Kadrovi klipa (Video AI) | mirno, zum, švenk, početak i trajanje; klik otvara dio kao IN i OUT | radi | QNC, QNC-AI | dio |

### Prijepis

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Tekst po rečenicama s timecodeom | svaka rečenica svoj red | radi | QNC-AI | da |
| Izbor izjave dvama klikovima | prva i zadnja riječ; danas dvoklikom | dio | HTML | da |
| Označeni tekst | žuto-narančasta podloga, crvene oznake na krajevima | dio | HTML, QNC-AI | da |
| Izjava uzima stanku prije i poslije | od kraja prethodne do početka sljedeće riječi | nema | dogovor 25. 12. | da |
| Tekst i IN/OUT su isto | pomak jednoga mijenja drugo | radi | QNC, QNC-AI | da |
| Kursor u tekstu | strelice po riječima, Shift+strelice označavaju | radi | QNC-AI | ne |
| Riječ koja se izgovara | istaknuta dok klip svira | nema | HTML | ne |
| Skok na stanku između riječi | playhead usred stanke | nema | HTML | ne |
| Traženje u prijepisu | pojam i skok na sljedeći | radi | QNC-AI | ne |
| Kopiraj tekst | označeno ili cijeli prijepis | radi | QNC, HTML | ne |
| Prijepis dok klip svira | kad klip još nije prepisan | radi | QNC-AI | ne |
| Red klipova za prijepis, ponovni prijepis, brisanje prijepisa | samo u bazi projekta | radi | QNC, QNC-AI | ne |
| Prijevod prijepisa | izvorni tekst ostaje | nema | v5 | ne |

### Izrada izjave

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Dodaj izjavu | gumb, Shift+S ili Enter; oznake se zatim očiste | radi | v5, QNC, HTML | da |
| Potpis: ime i funkcija | bez imena se ne sprema; naknadno se uređuje | radi | QNC-AI, HTML | da |
| Ista izjava već postoji | pita prepisati ili odustati | radi | QNC | ne |
| Složena izjava | novi dio izabranoj izjavi, spoj Rez, Smooth ili Blic | radi | QNC, QNC-AI | da |
| Popis dijelova sa slikom i vremenom | promjena spoja, premještanje i brisanje dijela | dio | HTML, QNC-AI | ne |
| Ažuriraj | promijenjeni IN i OUT otvorene izjave | radi | QNC-AI, HTML | ne |
| Slike početka i kraja izjave | poster je slika na IN-u | radi | v5, QNC | dio |
| Iskorišteni dijelovi zasivljeni | na timelineu; u tekstu prijepisa nema | dio | QNC-AI, HTML | da |
| Brisanje izjave | briše i njezine blokove; Undo vraća oboje | radi | QNC-AI | ne |

## 4. Source timeline i zoom (isti na svakom ekranu)

### Osnovno

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Naziv, početak, playhead, kraj i trajanje izbora | timecode izvora | radi | v5, QNC-AI | dio |
| Trake A1, V, A2 | val, 13 sličica, val | radi | v5, QNC | da |
| Klik stavlja playhead, povlačenje, kotačić | kotačić slika po slika | radi | v5, QNC | da |
| Space, strelice, Home, Alt+I | play, jedna slika, početak, na IN | radi | v5, QNC | dio |
| Skok za sekundu | Shift+strelica u prototipu; Shift danas označava tekst | nema | HTML | ne |
| J, K, L | natrag, stani, naprijed; ponovno 2x, 4x, 8x | radi | QNC | ne |
| Pusti izbor od IN do OUT | staje na OUT-u | radi | QNC-AI, HTML | ne |
| Monitor Auto i On | štedi sliku dok radi vanjski ekran | radi | QNC | da |
| Isti kadar u izvoru i priči | tipka F | radi | QNC | ne |

### IN i OUT

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| I i O, škare dvoklikom ili srednjom tipkom | prvi rez IN, drugi OUT | radi | v5, QNC | da |
| Uzmi oznaku | desni klik ili Ctrl+I, Ctrl+O; strelice, kotačić, povlačenje | radi | v5 (tipke), QNC | da |
| Enter sprema, Esc vraća, Undo vraća samo uzeto | isto pravilo svugdje | radi | QNC, QNC-AI | da |
| Trajanje po praznom slotu | Shift+I: IN na playhead, OUT po duljini slota | radi | v5, QNC | ne |
| Skok na sljedeću točku | početak, IN, OUT, kraj | radi | v5, QNC | ne |
| Lijepljenje na rez | tipka S | radi | QNC | ne |
| Na prethodnu ili sljedeću ključnu sliku | strelice gore i dolje dok je rub uzet | radi | QNC | ne |

### Zoom

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Tri slike: IN, player, OUT | ono što se mijenja je crveno; prozor se pomiče i ima Play, Spremi, Zatvori | radi | QNC, QNC-AI | da |
| J i L slike i tona, roll, slip | uzimaju se u zoomu klikom na njih | radi | QNC | ne |
| Precizan val i riječi oko reza | vidi se početak i kraj riječi | radi | QNC | ne |
| Traženje riječi unutar izjave | u donjoj traci zooma | radi | QNC-AI | ne |
| Povijest klipa | Ctrl+H, klik vraća | radi | QNC-AI | da |
| Play oko reza | Shift+K, ukrug | radi | QNC | ne |

### Ton

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Povećani val trake | klik na A1 ili A2, val preko slike | radi | v5, QNC | da |
| Izbor kanala za A1 i A2 | stupac kanala, strelice | radi | QNC | da |
| Razina i isključivanje trake | Ctrl+strelice 1 dB; lijevo isključi, desno uključi | radi | QNC | da |
| Linija razine s točkama | desni klik na liniju, gore i dolje, Delete | radi | QNC | da |
| Mjerač, NORM, AI i ZADRŽI | glasnoća po normi, AI ujednačava govor | radi | QNC | da |

## 5. Pisanje

### Prilog

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Prilog kao niz segmenata | OFF, izjava, stand-up, najava, odjava | radi | QNC-AI, HTML | da |
| Popis svih segmenata | broj, vrsta, početak teksta, početak, trajanje | dio | HTML, QNC-AI | da |
| Otvoren je jedan segment, ostali su linije | klik otvara i zatvara; pamti se koji | nema | HTML | da |
| Redoslijed i uklanjanje segmenta | gumbi, povlačenje | radi | v5, QNC, HTML | da |
| Izjave koje čekaju i Složi kostur | jednim klikom sve u prilog | radi | QNC-AI | da |
| Izjava u prilogu | slika, trajanje, timecode od-do, klip, potpis, tekst | radi | QNC-AI | dio |
| Skraćivanje izjave brisanjem riječi ili slova | reže sliku i ton na tišini | radi | QNC, QNC-AI | dio |
| Vrste blokova po redakciji | profil skripte uređuje korisnik | radi | QNC | ne |

### Tekst OFF-a

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Dijelovi rečenice jedan ispod drugoga | Enter dijeli, Backspace spaja; u programu su danas M markeri u tekstu | dio | HTML, QNC | da |
| Broj riječi i vrijeme čitanja | po brzini novinara, dok se piše | radi | QNC, HTML | da |
| Trajanje svakog dijela | i zbroj do tog mjesta | dio | HTML, QNC-AI | dio |
| Veličina slova | gumbi manje i više | nema | HTML | ne |
| Računalo čita OFF naglas | novinarovom brzinom, kad se ne smije čitati | nema | HTML | ne |
| Zalijepljeno gubi oblikovanje | ostaje samo tekst | radi | HTML | da |

### Pokrivalice kao želja

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Pojmovi s brojem kadrova | što je AI našao u materijalu projekta | radi | QNC, HTML | da |
| Kadar ili grupa uz dio teksta | klik ili povlačenje; montažer odlučuje | dio | HTML | da |
| Napomena montažeru uz dio teksta | i za kadar kojeg nema | dio | HTML, QNC-AI | da |
| Predloži pokrivalice | prema tekstu OFF-a; Prihvati ili Odbaci | radi | QNC, QNC-AI | dio |
| Upozorenje na prazna mjesta | koliko ih nedostaje | dio | HTML | dio |
| Filter pojmova | upiše se početak pojma | nema | HTML | ne |
| Više kadrova na jednom dijelu, zbroj trajanja | crveno kad su dulji od teksta | nema | HTML | ne |
| Pregled kadra prije stavljanja | vidi se i čuje na timelineu | dio | HTML, QNC-AI | ne |

## 6. Urednik i lektor

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Pošalji na pregled | stanje: čeka, vraćeno, odobreno | dio | HTML | da |
| Obrazac za pregled, A/V skripta, čisti tekst, MOS | dokumenti u mapi izvoza | radi | QNC, QNC-AI | ne |
| Napomena urednika uz segment | novinar je vidi iznad segmenta | nema | skica | da |
| Lektor ispravlja izravno | vidi se što je promijenjeno | nema | skica | da |
| Popis priloga za urednika i lektora | sa stanjem svakoga | nema | skica | da |
| Pregled cijelog priloga | tekst ili segmenti na vremenu, samo za čitanje | dio | HTML | drukčije |
| Potpisi za provjeru | ime i funkcija iz izjave | radi | QNC-AI | da |

## 7. Snimanje OFF-a

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Snimi i Stani | gumb ili R i Space; mikrofon se bira u Postavkama | radi | QNC (v5 plan) | dio |
| Više snimki istog OFF-a | sve ostaju, bira se koja vrijedi | radi | QNC, HTML | da |
| Provjera pročitanog | riječi krive, preskočene, dodane i postotak | radi | QNC, HTML | da |
| Čitanje svih OFF-ova odjednom | po tekstu se zna koji je to OFF | radi | QNC, HTML | da |
| Cijeli zaslon s velikim slovima | tekst prati glas, vidi se sljedeći OFF | nema | HTML, skica | da |
| Upozorenje odmah pri čitanju | danas tek nakon snimanja | nema | HTML | da |
| Složi OFF iz ispravnih dijelova više čitanja | kad nijedno nije cijelo | nema | HTML | da |
| Snimanje od izabrane riječi | i nastavak od prve koja nedostaje | nema | HTML | ne |
| Preslušaj snimku i složeni OFF | playhead ide po valu | dio | QNC, HTML | ne |
| Obriši snimku uz potvrdu | korak u povijesti | nema | HTML | ne |
| Promijenjen tekst traži novu snimku | upozorenje uz OFF | radi | QNC, HTML | da |
| Snimka iz kabine | klip se po tekstu podijeli na OFF-ove | radi | QNC, v5 (IN i OUT) | dio |
| Brzina čitanja | probno čitanje, dopunjava se iz snimki | dio | HTML | da |
| Pojačanje i mjerač mikrofona | mjerač postoji, pojačanje ne | dio | HTML | dio |
| Upozorenje na tihu snimku | mikrofon nije dao signal | radi | QNC | ne |
| Daljinski s mobitela | iz kabine na mreži | nema | dogovor 25. 12. | ne |
| Markeri dok se sluša OFF | marker počinje sljedeću pokrivalicu | dio | HTML, QNC | ne |

## 8. S-Story, M-Story i Story

### Prikaz

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Monitor za izvor ili cijelu priču | prelazi sam, prema onome što je kliknuto | radi | v5, QNC | da |
| Segmenti u redovima, ispod cijela priča | A1, slika s pokrivalicama, A2 | radi | v5, QNC | da |
| Preklopnik Segment i Wrap timeline | proporcionalno vremenu, podesiv zoom, bez listanja | nema | dogovor 25. 12. | da |
| Glasnoća, trajanje i mjesto u zaglavlju | A1 i A2 u LUFS | radi | v5, QNC | da |
| Verzije S-Storyja | više predmontaža iz istog materijala | radi | QNC | ne |
| S-Story se šalje, montažer odlučuje | pogledaj, M-Story ili Story; poslano se ne mijenja | nema | dogovor 25. 12. | da |
| Montažer vidi novinarov materijal samo za čitanje | sve korake | nema | dogovor 25. 12. | da |

### Segmenti

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Dodaj izjavu ili OFF iz izvora | gumb, Shift+T i Shift+V | radi | v5, QNC | dio |
| Redoslijed, zamjena i uređivanje segmenta | gore, dolje, zamijeni, uredi IN i OUT | radi | v5, QNC | dio |
| Isključen segment ostaje na popisu | može se vratiti ili trajno obrisati | radi | QNC (v5 bez vraćanja) | ne |
| Početak i kraj segmenta | Ctrl+Shift+I i Ctrl+Shift+O | radi | v5, QNC | ne |
| Najava i odjava slike (lead-in i lead-out) | iz postavki projekta | radi | QNC | ne |

### Markeri i pokrivalice

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| M marker | M, Shift+M, Shift+klik, srednja tipka | radi | v5, QNC | ne |
| Uzmi i pomakni marker | desni klik ili Ctrl+M; Enter, Esc, Delete | radi | QNC | ne |
| Slot ostaje kad se pokrivalica makne | prazan slot može se obrisati | radi | QNC-AI | da |
| Izbor slota, prvi prazni, više odjednom | Ctrl+S, klik na traku, povlačenje | radi | v5, QNC | dio |
| Brza pokrivalica i zamjena | B i Shift+O | radi | v5, QNC | da |
| Boja trake po trajanju pokrivalice | odmah se vidi prekratka | radi | QNC | da |
| Sync: pokrivanje uz govor priče | IN pa Space, OUT ili sljedeći marker zatvara | radi | v5, QNC | ne |
| AI pokrivalice po grupama | kadar se može premjestiti u drugu grupu | radi | QNC | da |
| Želja novinara uz slot | Prihvati stavlja kadar | nema | skica | da |
| Rez, Smooth, Blic na markeru | naknadno | dio | dogovor 29. 11. | ne |
| J, L, roll, slip i ton spoja | kao u zoomu izvora | radi | QNC | ne |

### Dodatne trake

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Dodatni tonovi, video, glazba | glavna je proširena, pomoćne uske | nema | dogovor 25. 12., HTML | da |
| Potpisi na slici | iz izjava ili ručno, ako ih radi montaža | nema | dogovor 25. 12. | da |
| Titl | posebna traka | nema | HTML | ne |

## 9. Izvoz

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Prozor izvoza | Original, PAL, NTSC, vlastiti predlošci | radi | QNC, QNC-AI (v5 jedan gumb) | da |
| Izvoz iz originala, A1 i A2 odvojeni | rad ide dalje, poruka na kraju s putanjom | radi | v5, QNC | dio |
| Express | iz dijelova koji se u pozadini već renderiraju | radi | QNC | ne |
| XML za drugi program montaže | iz slojeva, slika cijela ispod pokrivalica | radi | QNC, QNC-AI | da |
| Nacrt XML | snimljeni OFF-ovi i izjave prije montaže | radi | QNC, HTML | ne |
| Cue sheet za režiju | stvarni timecode, potpisi, prve i zadnje riječi | radi | QNC-AI | da |

## 10. Postavke

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Predlošci projekta | zaključani kao osnova, vlastiti po korisniku | radi | v5, QNC, QNC-AI |  |
| Lokacije | projekti, izvoz, baze, AI mapa | radi | v5, QNC-AI |  |
| Postavke montaže u predlošku | J i L tona na novom spoju; ostali pomoćnici nisu izvedeni | dio | QNC-AI |  |
| Format, stopa, glasnoća, brzina čitanja | po projektu | radi | v5, QNC |  |
| Predlošci izvoza i XML postavke | vlastiti predlošci, prenosive datoteke | dio | QNC-AI |  |
| AI: predlošci, motori, server, oznake kadrova | na računalu ili serveru, ništa u oblak | radi | QNC-AI |  |
| Korisnik: jezik, tipke, kotačić, mikrofon, navike | svatko svoje na istom računalu | radi | QNC-AI |  |
| Rasporedi tipki kao u Ediusu, Resolveu, Premiereu, Final Cutu i Avidu | izbor korisnika | radi | v5, QNC |  |
| Tray: što se vidi i što se otvara | po načinu rada | radi | QNC-AI |  |
| Što se vidi u naslovnom izborniku | kvačice za uloge i alate | nema | skica | da |
| Kako se otvara Story | zadnji izbor, Segment ili Wrap | nema | dogovor 25. 12. | da |
| Chat klijenti | web verzije, s oznakom nepročitanog | nema | skica | da |
| Uređivač izgleda | skrivena točka u naslovu: povlačenje, Spremi, Vrati | dio | QNC-pro, QNC-AI |  |

## 11. Tipke i miš

| Funkcija | Kako | Danas | Odakle | Skica |
|---|---|---|---|---|
| Jedno pravilo za sve | tipka radi, Ctrl uzima, Shift dodaje, Alt skače | radi | QNC, QNC-AI | dio |
| Miš po istom pravilu | lijevi stavlja i sprema, desni uzima, povlačenje vuče samo uzeto, kotačić kao strelice | radi | QNC, QNC-AI | dio |
| Touchpad i dodirni ekran | svaki sa svojom kartom | radi | QNC | ne |
| Pregled svih tipki | F1 | radi | QNC (v5 plan) | ne |
| Tipke miruju dok se piše | u polju i u tekstu | radi | v5, QNC | da |

## Radi u programu, a skica to nema

Ovo se gubilo pri svakom novom crtanju. Na ove retke izgled mora prvo paziti.

- **Zajedničko svim ekranima:** Redak s porukom; Undo izabranog objekta; Povijest projekta; Sve se samo sprema.
- **Izjave:** Klik otvara klip; Tipke po karticama; Kursor u tekstu; Traženje u prijepisu; Kopiraj tekst; Prijepis dok klip svira; Red klipova za prijepis, ponovni prijepis, brisanje prijepisa; Ista izjava već postoji; Ažuriraj; Brisanje izjave.
- **Source timeline i zoom (isti na svakom ekranu):** J, K, L; Pusti izbor od IN do OUT; Isti kadar u izvoru i priči; Trajanje po praznom slotu; Skok na sljedeću točku; Lijepljenje na rez; Na prethodnu ili sljedeću ključnu sliku; J i L slike i tona, roll, slip; Precizan val i riječi oko reza; Traženje riječi unutar izjave; Play oko reza.
- **Pisanje:** Vrste blokova po redakciji.
- **Urednik i lektor:** Obrazac za pregled, A/V skripta, čisti tekst, MOS.
- **Snimanje OFF-a:** Upozorenje na tihu snimku.
- **S-Story, M-Story i Story:** Verzije S-Storyja; Isključen segment ostaje na popisu; Početak i kraj segmenta; Najava i odjava slike (lead-in i lead-out); M marker; Uzmi i pomakni marker; Sync: pokrivanje uz govor priče; J, L, roll, slip i ton spoja.
- **Izvoz:** Express; Nacrt XML.
- **Tipke i miš:** Touchpad i dodirni ekran; Pregled svih tipki.

## Gdje se verzije razlikuju

Već odlučeno, vrijedi odluka:

| Pitanje | Verzije | Vrijedi |
|---|---|---|
| Izbor izjave u prijepisu | HTML jedan klik, QNC-AI dvoklik | jedan klik (25. 12.) |
| Prozori | v5 i QNC jedan prozor, QNC-AI zasebni | jedan prozor koji mijenja izgled (2. 12.) |
| Tekst OFF-a | markeri u tekstu, redci, timeline ispod teksta | dijelovi rečenice jedan ispod drugoga, bez timelinea (26. 12.) |
| Pokrivalice kod novinara | uređivanje IN i OUT u Skriptu | novinar slaže i želi, montažer montira (26. 12.) |
| S-Story i Story | jedan zapis ili dva | odvojene priče, montažer učitava kopiju (25. 12.) |
| Biranje panela | Tab u krug, Alt+strelice, Tab+strelice | F2 do F7 i Ctrl+Shift+strelice (29. 11.), još nije izvedeno |
| XML | iz ravne liste ili iz slojeva | iz slojeva (25. 12.), izvedeno |

Još nije odlučeno:

1. **Snimanje prije odobrenja.** U HTML-u je bilo zaključano dok urednik ne odobri; skica ga ne zaključava.
2. **Raspon S-Storyja kod novinara.** Danas ima sve alate montaže. Ako novinar samo slaže, treba odlučiti što od njih ostaje.
3. **Dvoje ljudi na istom prilogu.** HTML je pokazivao tko je u kojem segmentu i zaključavao ga; u programu toga nema.
4. **Shift+strelica.** U HTML-u skok za sekundu, u QNC-AI-ju označavanje teksta.
