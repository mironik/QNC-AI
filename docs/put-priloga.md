# Put jednog priloga, od kartice do izvoza

Nacrt za ispravljanje, 2026-12-25. Precrtajte, dopišite ili samo recite broj koraka i što nije točno.

Stanje: **radi** = postoji u današnjoj aplikaciji; **dio** = postoji, ali ne cijelo; **skica** = dogovoreno ili nacrtano, u programu ga nema.

| # | Tko | Što radi | Što vidi | Što nastaje | Stanje |
|---|---|---|---|---|---|
| 1 | Novinar ili snimatelj | Ubaci karticu | Prozor uvoza: koliko je kopirano i što se još radi | Baza kartice: klipovi, sličice, val, prijepis | radi |
| 2 | Nitko, ide samo | Kad su klipovi kopirani i prepisani, na laptopu se **same otvaraju Izjave**; AI kadrovi rade dalje u pozadini | Izjave | | radi (način Breaking news) |
| 3 | Novinar | **Izjave:** čita prijepis i bira izjave, upiše tko govori | Klipovi, slika, prijepis, izabrane izjave | Izjave s potpisom | dio: danas dvoklik, dogovoren jedan klik |
| 4 | Novinar | Prvi prelazak na Pisanje: ispuni zaglavlje | Obrazac preko prozora | Projekt, nazvan po radnom nazivu | radi |
| 5 | Novinar | **Pisanje:** piše OFF-ove i slaže izjave, uz stalnu procjenu trajanja po svojoj brzini čitanja | Prilog kao niz OFF-ova i izjava, trajanje i preostalo | Tekst priloga | dio: brzina je postavka projekta, ne uči se iz snimki |
| 6 | Novinar | Kad završi, šalje uredniku i lektoru; tko od njih i kojim redom ovisi o redakciji | Stanje: čeka, vraćeno, odobreno | Poslan tekst | dio: samo dokument, bez slanja i stanja |
| 7 | Novinar, **dok čeka** | Tekstualna montaža priloga; pokrivalice dodaje kao želju ili cilj, ili samo napiše prijedlog montažeru | Tekst OFF-a podijeljen na dijelove, uz svaki želja ili napomena | Upute montažeru | dio: danas jedna želja za cijeli OFF |
| 8 | Urednik i lektor | Pročitaju i isprave | Tekst priloga i potpisi | Tekst s ispravcima | skica |
| 9 | Novinar | Vraćeni tekst ispravi; želje i napomene ostaju uz svoj dio teksta | Što je promijenjeno | Konačan tekst | skica |
| 10 | Novinar | **Tek sada čita OFF-ove**, na jedan od tri načina ispod | Prozor za čitanje preko cijelog zaslona | Snimljeni i provjereni OFF-ovi | dio |
| 11 | Novinar | **S-Story:** pregleda predmontažu i pošalje je montažeru | Svaki OFF i izjava u svom redu | Kopija koja se više ne mijenja | dio: slanja nema |
| 12 | Montažer | Pogleda poslano i odluči: samo gledati, učitati u M-Story ili u Story | Novinarov materijal, samo za čitanje | Montažerova kopija | skica |
| 13 | Montažer | **Story:** rezovi, pokrivalice, ton, dodatne trake, potpisi | Segmenti ili Wrap timeline | Gotova montaža | dio: bez dodatnih traka i preklopnika |
| 14 | Montažer | Pregleda cijeli prilog, provjeri trajanje i razine | Cijeli prilog, veliki monitor | | radi |
| 15 | Montažer | **Izvoz:** datoteka za emitiranje, XML za drugi program, popis za režiju | Izbor vrste izvoza, napredak | Datoteka, XML, popis za režiju | radi |

## Aktivni projekt (vrijedi u svakom koraku)

- Naziv se pita samo jednom, kad novinar prvi put prelazi s izjava na pisanje. Dok je projekt otvoren, povratak na Izjave i natrag na Pisanje ne traži ga ponovno: nova izjava ide u isti projekt (korisnik 2026-12-25).
- Novi projekt nastaje tek kad se postojeći zatvori. Zatvaranje ništa ne briše; zatim se otvara drugi projekt ili pravi novi (kao Close project u QNC-u).
- Predloženo: i kartica ubačena dok je projekt otvoren dodaje se tom projektu. U programu danas nije tako: u načinu Breaking news nakon uvoza nove kartice aktivna postaje njezina baza, pa Script ponovno pita za projekt.

## Vrijeme priloga (vrijedi u svakom koraku)

U svakom trenutku i u svakom prikazu vidi se koliko prilog smije trajati, koliko je potrošeno i koliko je ostalo, odnosno za koliko je duži od dopuštenog (korisnik 2026-12-25).

- Izjave imaju svoje stvarno trajanje, pročitan OFF trajanje izabranog čitanja, a nepročitan OFF procjenu po novinarovoj brzini čitanja. Dok ima procjene, piše "oko".
- Kad se tekst promijeni nakon čitanja, za taj OFF opet vrijedi procjena i treba ga ponovno pročitati.
- Brzina se mjeri probnim čitanjem: kratki tekst i štoperica od Počni do Gotovo. Zatim je dopunjava svako čitanje s barem 6 ispravnih riječi: prosjek zadnjih 10, a probno čitanje vrijedi dvostruko (preuzeto iz ranije skice Snimanje OFF-a). U programu je danas samo ručna postavka brzine.

## Čitanje OFF-ova (korak 10)

Prozor preko cijelog zaslona s velikim slovima. OFF-ovi idu jedan za drugim, a tekst prati čitanje (karaoke). Isti OFF smije se pročitati više puta. Prepoznavanje govora uspoređuje pročitano s tekstom: odmah upozori ako OFF nije ispravno pročitan i po tekstu zna koji je to OFF, pa ga zapiše kao njegovu snimku.

Pravila čitanja (korisnik 2026-12-25; nacrtano u skici, prikaz Snimanje, gumb "Čitaj sve OFF-ove"):

- Dok se čita jedan OFF, ispod njega se vidi i sljedeći.
- Ispravno pročitan OFF ne prelazi sam na sljedeći: novinar ga smije ponoviti zbog akcenta ili brzine.
- Prelazak nastaje tek kad novinar počne čitati sljedeći OFF: program ga prepozna po tekstu, dotadašnje čitanje zapiše, a dalje provjerava po novom tekstu.
- Kad ni jedno čitanje nije cijelo ispravno, OFF se može složiti iz ispravno pročitanih dijelova više čitanja (prinudni OFF). Moguće je samo kad je svaka riječ barem jednom pročitana ispravno.
- Snima se sve. Svako čitanje ostaje na popisu: neuspješno pokazuje greške, uspješno je zeleno.
- Pretpostavljeno: od više ispravnih čitanja koristi se zadnje, a novinar može izabrati drugo.

| Način | Kako ide | Stanje |
|---|---|---|
| Na svom računalu | Čita iz prozora za čitanje u svoj mikrofon | dio, vidi ispod |
| U kabini, bez mreže | Kabina snimi, novinar povuče ton u prilog, a program ga po tekstu podijeli na OFF-ove | radi u MA Audiju |
| U kabini, na mreži | Mobitelom ili drugim daljinskim upravljačem pokreće čitanje na svom računalu | nema |

Što danas postoji u kodu (pregledano čitanjem, nije isprobano):

- **Postoji:** snimanje cijelog priloga odjednom i više čitanja istog OFF-a, prepoznavanje koji je OFF po tekstu, usporedba riječ po riječ (pročitano, krivo, preskočeno, dodano) s postotkom.
- **Djelomično:** novo čitanje označava se pritiskom (razmaknica, klik); provjera dolazi tek nakon snimanja, ne za vrijeme čitanja.
- **Ne postoji:** prozor s velikim slovima, tekst koji prati glas, upozorenje odmah, slaganje OFF-a iz više čitanja, daljinski s mobitela, brzina čitanja naučena iz ranijih snimki.

## Breaking news

Isti put, samo kraći: koraci 6, 8 i 9 mogu se preskočiti, a jedna osoba može raditi sve.

## Još otvoreno

1. **Tko odobrava gotovu montažu** prije izvoza?
2. **Kada montažer smije početi?** Pretpostavljeno: čim postoje izjave.
3. **Tko radi potpise na slici?** Pretpostavljeno: režija po popisu, montažer samo kad tako odluči.
4. **Tko šalje na emitiranje i kamo?** Put sada završava datotekom u mapi za izvoz.
5. **Kabina na mreži:** pokreće li se samo novinarovo računalo ili se i ton iz kabine prima preko mreže?
