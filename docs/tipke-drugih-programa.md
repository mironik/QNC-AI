# Tipke drugih programa na QNC šiframa

Tipke su u `contracts/qnc-keyboard-shortcuts.json` (`presets`). Raspored drugog programa navodi samo ono
po čemu se razlikuje; sve ostalo ima QNC tipku, osim ako je tu tipku program dao nečemu drugom.
QNC funkcija kojoj je tipka tako uzeta dobila je Ctrl+Alt i svoje slovo.

## Izvori

| Program | Izvor | Pouzdanost |
|---|---|---|
| Avid Media Composer | LogicKeyboard, Media Composer 2019 (PDF); tutorialtactic.com za Ctrl kombinacije | dobra; Ctrl kombinacije iz jednog izvora |
| DaVinci Resolve | Blackmagic, popis kratica verzije 11 (PDF); skillademia.com za novije | dobra; import, export i pretraga nisu iz službenog popisa |
| Final Cut Pro | Apple, korisnički priručnik | dobra; Command je Ctrl, Option je Alt |
| EDIUS | Grass Valley, priručnici EDIUS 5.1 i Neo 3 | dobra, starija verzija |
| Adobe Premiere Pro | storyblocks.com, filmora.wondershare.com (Adobeova stranica nije bila dostupna) | srednja |

## Kako su povezane montažne naredbe

- Insert, Splice-in i Append dodaju segment (Talking Head).
- Overwrite, Connect i Place on top stavljaju pokrivalicu.
- Add marker i Add edit (rez) stavljaju M marker, jer je M u QNC-u spoj OUT/IN.
- Roll i Trim uzimaju M marker; Slip uzima slip.
- Match frame, snapping, play oko reza, skok na IN i skok na susjedni rez imaju istu funkciju u QNC-u.

## Naredbe koje drugi imaju, a QNC nema

Za kasniju odluku.

| Naredba | Tko je ima |
|---|---|
| Obriši IN, obriši OUT, obriši oboje | svi |
| Mark clip (IN i OUT cijelog klipa) | svi |
| Skok na OUT | svi |
| Skok na kraj | svi (End) |
| Korak od 5, 10 slika ili 1 s | svi |
| Play od IN do OUT | svi |
| Lift i Extract | Avid, Premiere |
| Ripple delete, brisanje praznine | Premiere, Resolve, EDIUS |
| Skraćenje ruba do playheada (Q/W, Shift+[ ]) | Premiere, Resolve, Final Cut, EDIUS |
| Produljenje reza do playheada (Extend) | Premiere, Resolve, Final Cut |
| Slide | Premiere, EDIUS |
| Marker kao bilješka (nije rez), skok po markerima | svi |
| Povećanje i smanjenje timelinea, cijeli timeline | svi |
| Izravan skok na određeni prozor ili panel | svi |
| Izrezivanje, kopiranje i lijepljenje klipova | svi (Ctrl+C/X/V zasad ostaju tekstu) |
