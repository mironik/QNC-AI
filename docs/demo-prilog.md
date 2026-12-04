# Demo prilog: "Kako nastaje prilog u QNC-AI"

Scenarij demo projekta koji se isporučuje uz aplikaciju (pravilo u AGENTS.md, odjeljak 3a, "Demo projekt").
Demo je običan projekt: korisnik ga otvara na početku, prolazi ga i u njemu isprobava sve, bez straha da
pokvari pravi rad. Prilog sam govori o tome što korisnik upravo radi, pa se uči na sadržaju, ne na uputama.

## Što je u projektu

- **Zaglavlje:** radni naziv "Kako nastaje prilog u QNC-AI", dozvoljeno trajanje 1:45, novinarka Ana Primjer,
  snimatelj i montažer izmišljeni.
- **Izvorni materijal (kartica demo projekta):** desetak klipova snimljenih za demo, vlastiti materijal
  (bez tuđih prava):
  1. novinarka s kamerom ubacuje karticu u čitač (krupno, ruka i kartica);
  2. ekran laptopa s trayem i prozorom ingesta (snimka ekrana);
  3. redakcija, opći plan, ljudi za stolovima;
  4. novinarka piše za laptopom (srednji plan, pa detalj tipkovnice);
  5. urednik čita na ekranu i nešto pokazuje (srednji plan);
  6. novinarka u gluhoj sobi ili kutu s mikrofonom snima OFF;
  7. montažer za stolom, dva monitora (opći, pa detalj miša);
  8. izjava urednika Marka Uzorka (srednji plan, jedan klip od 1:20, s dvije upotrebljive rečenice i
     jednim zastojem između njih, za složenu izjavu);
  9. izjava novinarke Ane Primjer (srednji plan, 40 s);
  10. stand-up novinarke ispred zgrade redakcije (20 s).
- **Prijepisi:** gotovi, hrvatskim modelom, kako bi ih ingest napravio.
- **Oznake kadrova (SigLIP):** gotove; pojmovi u pokrivalicama: kartica, laptop, redakcija, tipkovnica,
  urednik, mikrofon, montaža, monitor, zgrada.
- **Stanje:** prilog je napisan do kraja i odobren, OFF-ovi su snimljeni (jedan od njih složen iz dvije
  snimke), pa korisnik odmah vidi gotov prilog u Pregledu. Zadaci uz segmente traže da ga sam mijenja.

## Segmenti

Brzina čitanja 140 riječi u minuti; trajanja su približna.

### Najava (studio, ne ulazi u trajanje priloga)

> Kako od kartice iz kamere za sat vremena nastaje gotov prilog? Naša novinarka isprobala je novi
> sustav za montažu vijesti. Evo što je naučila.

*Zadatak:* najava je siva dok se piše prilog. Kliknite u nju, promijenite rečenicu; u brojačima se ništa
ne mijenja, jer najava ne ulazi u trajanje priloga.

### 1 OFF · oko 0:12 · pokrivalice: kartica, laptop

> Sve počinje karticom iz kamere. Čim je ubacite u čitač, ⓜ računalo samo prepozna kameru, kopira
> materijal i napravi prijepis svega što je izgovoreno.

*Zadatak:* tekst ima jedan M marker; između markera su dvije pokrivalice. Dodajte marker (Shift + klik u
tekst) iza riječi "kopira" i pogledajte kako se traka V2 podijeli na tri dijela.

### 2 IZJAVA · Ana Primjer, novinarka · oko 0:09

> Prije sam pola sata tražila rečenicu koju sam čula na snimanju. Sada je samo pronađem u prijepisu i
> označim.

*Zadatak:* otvorite izjavu, u prijepisu kliknite prvu pa zadnju riječ druge rečenice i "Dodaj izjavu";
prozor traži ime i funkciju prije nego što izjava nastane.

### 3 OFF · oko 0:14 · pokrivalice: redakcija, tipkovnica, laptop

> Prilog se piše u Skriptu, red po red, kao na papiru. ⓜ OFF-ove piše novinar, izjave dodaje iz
> prijepisa, ⓜ a ispod teksta bira pojmove koje je analiza kadrova pronašla u materijalu.

*Zadatak:* u izborniku Pokrivalice ispod teksta isključite "laptop" i uključite "monitor"; na traci V2
svaki dio nudi samo izabrane pojmove, a klik bira jedan.

### 4 IZJAVA (složena) · Marko Uzorak, urednik · oko 0:12

> Tekst dobijem na pregled čim je napisan. [Smooth] Ispravke vratim novinaru, a on ih unese u isti
> scenarij, pa ništa ne treba prepisivati.

Dva dijela iz istog klipa, između njih je zastoj koji je izrezan; spoj je Smooth.

*Zadatak:* u desnom panelu promijenite spoj iz Smooth u Rez i preslušajte razliku.

### 5 OFF · oko 0:13 · pokrivalice: urednik, monitor

> Kad urednik odobri tekst, novinar snima OFF. ⓜ Dok čita, sustav sluša i označi gdje je pročitano
> točno; ako zapne, ponovi samo ono što nedostaje.

Ovaj OFF je u demo projektu složen iz dvije snimke (riječi 1–14 i 15–23), da korisnik vidi kako to izgleda.

*Zadatak:* otvorite Snimanje, presnimite ovaj OFF od riječi 15 i pogledajte red "Za prilog".

### 6 STAND-UP · Ana Primjer · oko 0:10

> Snimljeni OFF odmah zamijeni procjenu iz teksta: trajanje priloga sada je stvarno, do slike.

*Zadatak:* u Pregledu prebacite na VIDEO i usporedite trajanje snimljenog OFF-a 5 s OFF-om 7, koji još nije
snimljen.

### 7 OFF · oko 0:15 · pokrivalice: montaža, monitor, miš

> Montažer otvara isti prilog. ⓜ Vidi tekst, izjave i snimljene OFF-ove na vremenskim crtama, kao u
> programu za montažu, ⓜ i samo postavlja kadrove tamo gdje ih je novinar tražio.

Ovaj OFF namjerno nije snimljen.

*Zadatak:* snimite ga u Snimanju; u Editu na traci A1 pojavi se val snimke, a brojači se pomaknu.

### 8 IZJAVA · Marko Uzorak, urednik · oko 0:08

> Prilog više ne putuje s računala na računalo. Svi rade na jednom, i svatko vidi isto.

### Odjava (studio)

> Demo prilog možete otvoriti kad god želite: ostaje kakav je isporučen.

## Tijek rada koji demo pokazuje

1. **Skript:** izjave iz prijepisa, OFF-ovi s markerima i pokrivalicama, najava i odjava.
2. **Pregled (TXT):** cijeli prilog kao tekst, onako kako ide uredniku; "Pošalji uredniku".
3. **Skript:** ispravke urednika, pa opet Pregled; "Odobreno" kad je sve u redu.
4. **Snimanje:** OFF-ovi, ponavljanje samo dijela koji nije dobro pročitan.
5. **Pregled (VIDEO):** prilog sa snimljenim OFF-ovima i pokrivalicama.
6. **Edit:** montaža na istom prilogu.

Pregled se otvara kad god korisnik želi vidjeti kako prilog izgleda; nije korak, nego pomoć.

## Otvoreno

- Snimiti izvorni materijal (popis gore) i izjave; tekst izjava i OFF-ova smije se prilagoditi onome što
  je stvarno snimljeno.
- Odrediti gdje se demo nudi: pri prvom pokretanju aplikacije i u popisu projekata.
- Kada aplikacija dobije novu mogućnost, demo dobiva segment ili zadatak za nju.
