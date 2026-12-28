# UI resursi

Korisnik 2026-12-26: "moras imati definiranje UI resurse, njih koristis za slaganje UI, resursi kupe stil iz stilova".
Korisnik 2026-12-27: "resurs je stil"; "svi resursi zasnivani na zajednickom stilu"; "UI je tabla, nista ne radi".
Resurs je definicija; forma je njegova primjena i ovdje se ne opisuje. Raspored i izgled formi odreduje korisnik, jednu
po jednu, tek kad je okruzenje gotovo; stare forme nisu uzor.

1. Stil je jedan: `style/qnc.style.json`. Boje (`colors`), slova (`controls`, `text`), crte (`line`), zaobljenja (`corner`),
   razmaci (`space`), stanja pod misem (`state`). Osnovni izgled prozora je jedan (`qnc_desktop_theme::apply`).
2. Resursi (`qnc-ui-kit`) izlaze iz tog stila i nemaju nista svoje: ni boju, ni mjeru, ni zaobljenje.
3. Ploca (`contracts/boards/*.board.json`, crta je `qnc-ui-board`) kaze sto stoji gdje i koju sifru salje. Vrijednosti daje kod,
   a ploca mu vraca sifru onoga sto je pritisnuto.

4. Slova su sistemska, Segoe UI (`letters.file`); racunalo koje ih nema zadrzava slova ugradena u program. Sav tekst je 14
   (`controls.font_ui`), izbornik 18 (`navigation.font`), header 20 (`title_bar.font`), naslov prozora i dijaloga 18 (`dialog.title_larger`). Nista nije
   manje od teksta (testovi u `qnc-ui-kit` i `qnc-style`).

| Resurs | Naziv | U ploci (`is`) |
| --- | --- | --- |
| Glavni gumb | `main_button` | `buttons`, `answers`: `kind` `main` |
| Obican gumb (i ukljucen) | `button`, na zadanom mjestu `button_in` | `plain` |
| Mali gumb u retku | `small_button` | `small` |
| Opasan gumb (brisanje, snimanje) | `danger_button` | `danger` |
| Ispunjen gumb uz pretragu | `filled_button` | `filled` |
| Red gumba, desno, glavni krajnji desni | `answer_row`, `show_form_action_bar` | `answers` |
| Prekidac s dvije strane | `show_two_way_switch` | `switch` |
| Natpis | `title`, `heading`, `plain`, `muted`, `small`, `error`, `words` (boja stanja) | `words` s `tone` |
| Polje za upis | `text_field`, `row_field`, `search_field`, `text_area` | `field` |
| Redak s nazivom i poljem | `field_row`, `field_row_with_buttons` | `field` s `beside` |
| Kvacica | `check_box` | `check` |
| Izbornik | `menu` | `menu` |
| Redak popisa | `list_row` | `list` |
| Kartica (tab) | `tab` | `tabs` |
| Crta | `rule` | `rule` |
| Okvir panela i kartice | `panel_frame`, `card_frame` | `panel`, `card` |
| Prozor nad desktopom | `window`, `window_title`, `dialog_frame`, `dialog_shade` | `window` ploce |
| Plutajuca forma | `window_ground`, `window_head`, `window_frame` | - |
| Naslovna traka | `bar_ground`, `bar_title`, `header_icon` (nevidljivi gumbi istih dimenzija, grupa stila `header_icons`) | `title-bar.board.json` |
| Dijelovi headera: izbornik koraka iza `>` (otvoren dok je fokus na njemu; izabrani korak stoji izmedju `<` i `>`; nazivi u `languages/<jezik>/header.json`), naziv priloga u sredini (boja `header_name`), Online s brojem, torta s postotkom (velicine zupcanika) | `header_steps`, `header_name`, `header_online`, `header_work` (grupa `header_parts`, boje `header_work`) | - |
| Red izbornika ispod headera (visina `navigation.row_height`): prazan, a uz korak u fokusu podizbornik u liniji i vremena desno | `menu_row`, `menu_items`, `menu_times` | - |
| Stavka navigacije | `nav_item` | `navigation` |
| Napredak | `progress`, `progress_row`, `chip` | `progress`, `works`, `chip` |
| Kartica klipa | `clip_card` | `clips` |
| Slika s vremenom preko nje | `picture` | `picture` |
| Trake na jednoj osi vremena: slike, ton s linijom razine, slotovi i pokrivalice, rijeci; vec iskoristeni dijelovi klipa sivi (`used`); playhead, IN, OUT i M | `axis` | `axis` s `tracks`, `marks`, `within` |
| Mjeraci tona, jedan ispod drugoga | `meters` | `meters` s `sounds` |
| Traka dijela forme: kartice, gumbi, vrijeme; svoja podloga i crta ispod | `part_bar` | `bar` s `cells` (`content`, `rest` ili mjera stila) |
| Izgovoreni tekst: oznaceno, rijec na playheadu, dodano, obrisano | `speech` | `speech` |
| Blok teksta s oznakom i vremenom | `text_block` | `blocks` |
| Poruka | `message` | `message` s `tone` |
| Oznaka stanja ili pojma s brojem | `tag` | `tags` |
| Vrijeme (timecode, trajanje) | `timecode` | `timecode` |
| Tipka tipkovnice | `key` | `key` |
| Gumb sa znakom | `sign_button` | `signs` |
| Broj u koracima, klizac | `stepper`, `slider` | `stepper`, `slider` |
| Tablica | `table_head`, `table_row` | `table` |
| Stablo (mape) | `tree_row` | `tree` |
| Imena | `list_row`, `sign_button`, `row_field` | `names` |

Testna forma sa svim resursima: `qnc-desk --show qnc-resources` (`contracts/boards/resources.board.json`).
Nijedan resurs ne zna za klip, pricu ni formu: dobije vrijednosti i vrati sifru. Stari paneli (pool, monitor, prijepis, timeline,
Story, zoom, scenarij) su forme, nisu resursi i nisu uzor.

Uzor izgleda (korisnik 2026-12-27: "to ti je stil koji si trebao sljediti"): izvorni QNC AI Media Assist, kod u commitu 572bfb3.
Podloge se razlikuju: header crn, red izbornika ispod njega najsvjetliji (`window.menu_row`), trake i donji dio `surface`, podnozje kartice `raised`, sadrzaj `bg`.
