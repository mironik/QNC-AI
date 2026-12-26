# Što se izgubilo kroz verzije QNC-a

Pregled od 25. 12. 2026. Pregledano: quick_news_cutter (v4), QNC_v5, prvi Rust QNC, QNC-shared, QNC-pro, QNC-AI s
tri nespojene grane, QGS, qnc-gpu-dma-lab, QIC i arhive. Samo čitanje koda, zapisa i povijesti; ništa nije pokretano
ni mijenjano. "Provjereno" znači da je nalaz pročitan i drugi put, izravno u kodu ili u izgrađenom programu. Ostalo
je iz jednog čitanja, pa se prije rada provjerava.

Vrijednost je procjena, ne odluka. Što se vraća, odlučuje korisnik.

## Odgovor na pitanje o zajedničkim mapama

Kod iz prvog QNC-a i QNC-shareda prenesen je gotovo sav. Nedostaju samo dvije namjerno zamijenjene kocke i
dijagnostički alati. Izgubljeno je **spajanje**: QNC je sve forme držao u jednom prozoru, a QNC-AI ih je 13. 11.
razdvojio ("za sada"). Što je radio taj prozor, ostalo je u kodu i nitko ga ne poziva.

## 1. Postoji samo na ovom disku

Popis za sigurnosnu kopiju. Ne govori je li nešto bolje rješenje; 120 commitova glavne grane je sama današnja aplikacija.

| Što | Gdje |
|---|---|
| Prvi prozor segmenata u Rustu (3 commita, 2. 12.) | grana `claude/modest-noether-584554`, nije na GitHubu |
| Devet opisa podsustava, oko 500 kB | `docs/salabahter` u radnoj mapi iste grane, nije ni u gitu |
| 121 commit glavne grane | `main`, nisu na GitHubu |
| Skice Skripta, prva verzija i verzije 2-5, te PDF od 6. 12. | `D:\11 QNC-Skript UI`, nisu u gitu |
| 16 commitova prvog QNC-a, 1 QNC-shareda, 1 grane od 28. 11. | nisu na GitHubu |

## 2. Postoji i radilo je, a danas nije spojeno ili uključeno

| Rješenje | Stanje | Provjereno | Posao |
|---|---|---|---|
| Ugrađeni dekoder playera (brzi skok, čitanje kartice unaprijed) | Riješeno 25. 12.: player, Story, prerender i qnc-app izgrađeni su s njim. Prije toga su gradnje bile bez njega; najgori skok 207-260 ms prema 456-490 ms. Provjere izdanja još nema | da | malo: gradnja s `libav` i provjera izdanja |
| Isti dekoder za AI Media Assist | Program nema tu opciju ni u `Cargo.toml` | da | malo |
| Zatvori projekt | Zove ga samo stari zajednički prozor `qnc-app` | da | malo |
| Aktivni projekt ostaje kad stigne nova kartica | Vrijedilo 14. 11.; od 18. 11. Breaking news postavlja bazu kartice umjesto projekta | da | malo do srednje |
| Pitanje "Nastavi: projekt / Novi projekt" | Postoji samo u Ingestu, ne na putu u Script | djelomično | malo |
| Put do MA Audija, MA Videa, S-Storyja i Storyja | Ne otvara ih nijedan gumb. Snimanje OFF-a je u MA Audiju | da | srednje |
| Slika programa preko cijelog HDMI ekrana | Zove je samo `qnc-app` | da | malo |
| Razlog neuspjelog prijepisa i red čekanja | Podaci se pune, nitko ih ne prikazuje; neuspjeli klip broji se kao gotov | djelomično | malo |
| Premještanje dijela složene izjave | Radnja i zapis postoje, nema gumba ni tipke | djelomično | malo |
| Prednost prijepisa za klip koji je korisnik kliknuo; normalni prioritet dok klip svira | Nestalo pri vraćanju na 19. 11. u podne | prioritet da | malo |
| Osvijetljeni dijelovi izabrane složene izjave u prijepisu | Funkcija postoji, nitko je ne zove | da | malo |
| Export XML u Postavkama | Sprema se, a izvoz ga ne čita | da | malo |

## 3. Grana od 28. 11.: gdje je kod ispravniji

**Zašto nije spojena.** Nema nijednog zapisa da je odbačena. Obje verzije kreću od istog commita (5c93145, 27. 11. u
23:49). Grana `claude/hungry-tesla-3f9797` rađena je cijeli 28. 11., a glavna se 29. 11. nastavila od istog mjesta s
novim auditom i granu nigdje ne spominje. Zato su neke greške popravljene dvaput, različito. Grana je na GitHubu,
osim zadnjeg commita. To što nešto nije spojeno ili nije na GitHubu ovdje ne govori ništa o kvaliteti.

**Provjereno testom.** Isti test pušten na oba koda 25. 12., glavna verzija u privremenoj kopiji:

| Što se traži | Glavna | Grana |
|---|---|---|
| Slika monitora nikad nije pola jedne i pola druge (3 pokušaja) | pada 3 od 3 | prolazi 3 od 3 |
| Izmjena koja se ne može upisati u povijest ne ostaje upisana bez nje | pada | prolazi |
| Povijest zooma vraća izabrani redak i odmah nakon spremanja | pada, vrati najstariji | prolazi |
| Od riječi čute dvaput ostaje ona s velikim slovom i interpunkcijom | pada | prolazi |
| Kopija baze u projekt radi i kad mapa ima `#` ili `%` u nazivu | pada, ne kopira ništa | prolazi |
| Otvaranje popisa projekata ne upisuje svaki put iste predloške | pada | prolazi |

Testove je pisala grana za svoje popravke, pa pokazuju da te greške u glavnoj postoje, a ne da je grana u svemu bolja.
Uz to na grani prolaze svi testovi 14 dotaknutih kocki.

**Provjereno čitanjem glavne verzije:** dok se jedna izjava sprema, sljedeća izmjena (dio, Ažuriraj, pomak oznake)
odbaci se bez poruke; izjava iz baze kartice obrisana ili skraćena u projektu može se pri sljedećem uvozu kopirati
ponovno.

**Gdje je ispravnija glavna verzija:**
- Ažuriraj briše IN i OUT (odluka od 29. 11.); grana ih zadržava.
- Popravci od 29. 11. kojih grana nema: kartice s istim putanjama ne prepisuju jedna drugu, "Zaustavi sve, pa Obriši"
  briše samo nedovršene baze, fini prijepis ne reže riječi, slike baze kopiraju se u projekt.
- Sve od 30. 11. nadalje: spajanje prijepisa, hrvatski model, Undo i potpis izjave, brisanje bloka s izjavom, Script,
  ingest bez prozora, XML iz slojeva.

**Napravljeno samo u grani, bez usporedbe koja bi rekla da je bolje u radu** (brojke su iz njezinih zapisa):
- Traka malih slika klipa: zoom oko 2,4 ms po slici prema medijanu 695 ms. Cijena je 59 MB i 34 s rada na svih 8 niti
  za klip od 2:39, a u uvozu dvije niti po klipu. Može usporiti uvoz; odlučuje proba s pravom karticom.
- AI slike (SigLIP) 146 ms prema 310 ms; traži model od 372 MB, koji je na ovom računalu.
- Monitor bez kopiranja slike, zoom koji ne čeka drugi klip, brži Undo, trajno zapisane izmjene dijelova složene
  izjave, dovršetak neuspjele kopije baze, izlaz iz traya koji gasi sve radnike.

**Preneseno 25. 12.:** svih šest popravaka iz tablice (`040499e`); testovi sada prolaze i na glavnoj.

**Zaključak:** osnova ostaje glavna verzija. Iz grane se ne spaja sve, nego se prenosi popravak po popravak, svaki sa
svojim testom.

Grana od 2. 12. (prozor segmenata) također nema zapis o odbacivanju. To je prvi korak koji samo prikazuje priču; dva
dana poslije rad je nastavljen u HTML skicama. Služi kao polazište, ne kao gotovo rješenje.

## 4. Dogovoreno u skicama 3.-9. 12., a nije u sadašnjoj skici

1. Markeri dok novinar sluša svoj pročitani OFF; pokrivalice liježu redom kojim ih je složio.
2. Računalo čita OFF novinarovom brzinom kad se ne smije čitati naglas. Hrvatski glas nije provjeren.
3. ~~Tekst montaža za svaki OFF, s dijelovima vezanim uz riječi.~~ Nacrtano 26. 12.
4. IN i OUT pokrivalice, i naknadno iz njezine kartice.
5. Više pokrivalica na istom dijelu teksta i filter pojmova.
6. Granica dijela pomiče se riječ po riječ (u skici se dio dijeli Enterom i spaja Backspaceom).
7. Povijest promjena: autor u boji, razlika teksta, vraćanje i snimki OFF-a.
8. Preslušavanje snimke i složenog OFF-a.
9. Snimanje od izabrane riječi.
10. Veličina slova OFF-a i razdjelnici koji se povlače.
11. Demo projekt koji uči rad (`docs/demo-prilog.md` u grani `claude/agitated-agnesi-fa4d28`).

### Mapa "11 QNC-Skript UI" (4.-8. 12., dvanaest verzija)

Verzije 6-12 iste su kao u gitu (grana `claude/agitated-agnesi-fa4d28`). Samo u toj mapi postoje prva verzija,
verzije 2-5 i PDF o RTX 5060 laptopu. Od verzije do verzije gotovo ništa nije nestajalo; gubitak je nastao kad je
25. 12. nacrtana nova skica. Uz popis iznad, u verziji 12 radilo je i ovo:

| Što | Verzija 12 | Sadašnja skica |
|---|---|---|
| Tekst, M marker i vremenska crta zajedno: marker u tekstu odmah dijeli B-roll ispod, svaki dio pokazuje trajanje i pojmove | za svaki OFF | 26. 12. drukčije, za svaki OFF: dijelovi rečenice stoje jedan ispod drugoga, uz svaki pokrivalica, bez vremenske crte (novinar slaže, ne montira); u S-Storyju i Storyju gumb M marker još ne radi |
| Popis svih segmenata s početkom teksta, početkom i trajanjem | redovi | vodoravna traka bez teksta |
| Pojmovi s brojem kadrova i polje "kadar kojeg nema na popisu" uz tekst | uz svaki OFF | vraćeno 26. 12.; kadar kojeg nema upisuje se u napomenu montažeru |
| Donja statusna traka: što slijedi iza otvorenog segmenta i gumbi za dodavanje | Skript i Edit | vraćena 26. 12. u sve novinarove korake; svi gumbi rade |
| Skok na razmak između riječi (Ctrl+Alt+strelice) | da | ne |
| Dio izjave: novi IN i OUT, premještanje | da | dodavanje da; Ažuriraj ne radi |
| Premještanje i zaključavanje traka u montaži | da | ne |
| Brisanje snimke uz potvrdu, snimke u povijesti | da | ne |
| Rad ostaje i kad se stranica zatvori | da | samo dok je otvorena |

Namjerno maknuto tijekom tih verzija, ne vraća se: stupac pokrivalica s kvačicama (zamijenjen pojmovima ispod
teksta), gumbi Tipke i Vrati primjer, prikaz priloga u redovima od 20 s u Pregledu (Wrap timeline danas ima Story).

PDF od 6. 12. je plan, ne kod: laptop s RTX 5060 umjesto Jetsona, Whisper large-v3 i lokalni jezični model, kamera
šalje FTP-om na laptop. Brojke su u njemu procjene. Alati u Pythonu protivni su pravilu "samo Rust"; prijem preko
Incominga već postoji.

## 5. Stare verzije (v4, v5), QNC-pro i pokusi

| Rješenje | Gdje je bilo | Danas | Vrijednost |
|---|---|---|---|
| Uvoz samo zvuka: mobitel, diktafon, glazba | v5 | preskače se (provjereno) | visoka |
| Prijevod prijepisa uz čuvanje izvornog teksta | v4, v5 | prevoditelj postoji, služi samo prijedlozima pokrivalica | visoka |
| Kopiranje originala u pozadini dok se radi s linkom | v5 | opcija postoji, ne radi | visoka |
| Evidencija kartica: koja, iz koje kamere, kada uvezena | QNC-pro; planirano 22. 11. | nema je | visoka |
| Naziv M markera, naslov i napomena pokrivalice | v4 | nema polja | srednja, malo posla |
| Puni HD na HDMI-ju preko dijeljene teksture | qnc-gpu-dma-lab: 10194 od 10194 slika na 50 Hz | izlaz je 960x540 | visoka, puno posla |
| Postavke se zapisuju preko nove datoteke | QNC-pro | izravan upis; prekid može ostaviti pola datoteke | srednja, malo posla |
| Uvoz samo izrezanih dijelova klipa | QNC, oznaka `subclip-parts-2026-10-23` | korisnik napustio "za sada" | po potrebi |

Većina iz v4 i v5 je preživjela, često bolja: markeri i slotovi, tipke, Undo, izvoz, miješanje 25 i 50 slika.

## 6. Greške iz ranijih audita koje su još otvorene (izbor)

- **Snimka OFF-a:** postojeća datoteka pod istim rednim brojem zaustavlja novu snimku; greška mikrofona usred
  snimanja se ne javlja (oboje provjereno). Popraviti prije gradnje čitanja OFF-ova.
- **Pozadinski rad** ima rok od jednog sata, i za veliku karticu (provjereno).
- **Povratak projekta** na raniji trenutak nije sve ili ništa.
- **Nestanak zvučnog uređaja** ostavlja player u stalnom ponovnom punjenju.
- **Forma otvorena iz uvoza** može se zatvoriti kad se zatvori tray.

Cijeli popis je u `AUDIT_PLAN.md` i `QNC-pro/docs/08-cjeloviti-audit-qnc-ai-2026-11-22.md`.

## 7. Nije izgubljeno, nego odlučeno ili odbačeno

- Čišćenje govora modelom: isprobano 25. 11., korisnik: "uništi ton".
- Grubi val, stupci CG u Scriptu, brisanje baze iz traya: maknuto po odluci korisnika.
- Zamjena playera QGS-om, vlastiti H.264 dekoder, intra segmenti oko playheada: mjereno, nije bolje.
- Chat, čitač OFF-ova i mobitel kao daljinski: nisu nađeni ni u jednoj staroj verziji; to su nove zamisli.
- Nikad napravljeno, bilo je samo u planu: potpis u slici, titlovi, zamućenje lica, okomiti kadar, umetanje segmenta
  na mjesto.

## Predloženi redoslijed

1. Sačuvati ono što postoji samo na ovom disku (odjeljak 1).
2. Ponovno izgraditi programe s ugrađenim dekoderom i dodati provjeru izdanja.
3. Aktivni projekt i Zatvori projekt.
4. Snimka OFF-a, otvorene greške.
5. Iz grane od 28. 11. šest popravaka potvrđenih testom, zatim izjave; traka malih slika tek nakon probe s karticom.
6. Skica: markeri uz slušanje OFF-a, preslušavanje snimki, Tekst montaža za sve OFF-ove.
7. Prozor segmenata iz grane od 2. 12. kao polazište za jedan prozor u Rustu.

## Nije provjereno

- Ništa nije isprobano uživo; brojke su iz zapisa i dijelom s drugog računala.
- Male razlike unutar istoimenih funkcija između QNC-a i QNC-AI-ja.
- Srednje teške greške iz `AUDIT_PLAN.md` nisu redom pregledane.
