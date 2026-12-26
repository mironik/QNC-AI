# Jezici sucelja

Svaki jezik je jedna mapa: `en` (osnovni), `hr`, `de`, `fr`, `it`, `es`. Program je cita kad se pokrene, pa se prijevod
ispravlja ili dodaje bez izgradnje programa.

## Novi jezik

1. Napravite mapu s oznakom jezika, npr. `languages/sl`.
2. Kopirajte u nju datoteke iz `languages/en` (ime datoteke je slobodno, cita se svaki `.json`).
3. U svakoj promijenite `"language"` u oznaku mape, a `"name"` u naziv jezika na tom jeziku (`"Slovenščina"`).
4. Prevedite desnu stranu svakog retka. Sifra lijevo i mjesta u zagradama (`{name}`) ostaju isti.
5. Pokrenite program ponovno: jezik je u Postavkama, Korisnik, Jezik.

Prijevod ne mora biti cijeli: tekst kojeg nema je na engleskom. Datoteka koju program ne moze procitati se preskace, a
razlog pise u `data/diagnostics/player.log` (`ui-text`).

## Pravila

- Novi tekst u programu najprije dobiva sifru i engleski tekst (`languages/en`), zatim sve ostale jezike iz ove mape.
- Test kocke `qnc-ui-text` pada kad jeziku u ovoj mapi fali tekst ili mjesto u zagradama.
- Jezik sucelja nije jezik govora: na kojem se jeziku pise prijepis bira predlozak projekta.
