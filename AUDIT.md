# Code-Audit kopuz-audiomuse, 2026-11-29, Stand f276f55

## Urteil
Das Repo ist gut wartbar. Es ist klein und so aufgeteilt, wie `ARCHITECTURE.md` es beschreibt, und kein Baustein ruft einen über ihm auf. Alle 42 Tests laufen durch, und die Kernlogik ist abgedeckt. Die Funde sind klein. Der wichtigste: Die Suche nach ähnlich klingenden Songs steht zweimal im Code, und die beiden Stellen müssen von Hand gleich gehalten werden. Dies ist das erste Audit, einen Vergleich mit früher gibt es darum nicht.

## Kennzahlen
| | letztes Audit | jetzt |
|---|---|---|
| Quelldateien | kein früheres Audit | 10 Rust-Dateien (die Strukturprüfung zählt 14 Dateien, mit Skripten und Werkzeug) |
| Einträge in der Bestandsliste | kein früheres Audit | 0 |
| größte Datei (Zeilen) | kein früheres Audit | 505 (`src/audiomuse.rs`, davon gut 200 Zeilen Tests) |
| längste Funktion (Zeilen) | kein früheres Audit | 58 (`panel::render`) |

## Funde

### 1. Die ähnlich klingenden Songs werden an zwei Stellen gleich berechnet.
Die Aktion „Play sound-alikes“ und das Panel „Sounds like“ machen dasselbe: Sie holen die Songs eines Albums oder Künstlers, wählen einige davon aus, fragen den Server nach ähnlichen Songs, ordnen die Treffer, lassen die eigenen Songs weg und behalten die ersten 50. Diese Schritte stehen in beiden Dateien. Ändert jemand, wie gewählt wird (etwa auch den eigenen Künstler weglassen), muss er beide Stellen finden und gleich ändern. Dass sie schon heute auseinanderlaufen, zeigt eine Zahl: Das Panel wählt zwei Songs aus, die Aktion vier. Die Liste im Panel kann deshalb andere Songs zeigen als die, die sein Knopf dann abspielt. Vorschlag: Eine gemeinsame Funktion in `src/picks.rs` liefert die geordneten Sound-alikes einer Songliste, und Aktion und Panel rufen nur noch sie auf. Aufwand klein. Risiko gering, beide Wege haben Tests. Beleg: `src/actions.rs:72`, `src/actions.rs:89`, `src/actions.rs:20`, `src/panel.rs:55`, `src/panel.rs:73`, `src/panel.rs:16`.

### 2. Namen aus dem Manifest stehen ein zweites Mal im Code, und nichts prüft, dass sie gleich bleiben.
Das Manifest `kopuz-plugin.toml` nennt die Aktionen (`describe`, `sound`, `alikes`), das Panel (`sounds-like`) und die Einstellungen (`url`, `token`). Der Code schreibt dieselben Namen noch einmal hin, ebenso die Aufschrift „Play sound-alikes“ für den Knopf im Panel. Wer einen davon nur an einer Stelle umbenennt, merkt es erst im laufenden kopuz: Die Aktion meldet dann „This plugin has no action …“, oder eine Einstellung kommt leer an. Kein Test fängt das ab. Vorschlag: Ein Test liest das Manifest und prüft, dass jede Aktion, jedes Panel und jedes Feld dort zu einem Namen im Code passt. Aufwand klein. Risiko gering, der Fund ist selbst ein Test. Beleg: `kopuz-plugin.toml:17`, `kopuz-plugin.toml:24`, `kopuz-plugin.toml:30`, `kopuz-plugin.toml:36`, `kopuz-plugin.toml:41`, `kopuz-plugin.toml:42`, `kopuz-plugin.toml:46`, `src/actions.rs:11`, `src/panel.rs:13`, `src/panel.rs:19`, `src/lib.rs:28`.

### 3. „Sound“ und „profile“ heißen zwei verschiedene Dinge.
Die Aktion „Play your sound“ heißt im Code `sound` und spielt das Hörprofil, das der Server von einem Nutzer hat (beim Server „fingerprint“). Die Datei `src/sound.rs` macht aber etwas anderes: Sie fasst Genres und Stimmungen eines Albums in Worte, und ihre Funktion heißt ausgerechnet `profile`. Wer an „your sound“ etwas ändern will, landet in der falschen Datei. Wer „profile“ sucht, findet beides. Vorschlag: Die Datei `sound.rs` und ihre Funktion nach dem benennen, was sie tun (etwa Beschreibung eines Albumklangs), und „sound“ und „profile“ nur noch für das Hörprofil verwenden. Aufwand klein, nur Umbenennen. Risiko gering, Tests vorhanden. Beleg: `src/actions.rs:12`, `src/actions.rs:62`, `src/actions.rs:66`, `src/sound.rs:1`, `src/sound.rs:33`, `src/panel.rs:11`, `src/audiomuse.rs:243`.

### 4. Das Zeitbudget eines Panels ist auf zwei Dateien verteilt.
kopuz bricht einen Aufruf ab, der zu lange wartet. Wie lange das Panel braucht, ergibt sich aus zwei Zahlen: Wie viele Songs es auswählt (zwei, in `src/picks.rs`) und wie lange eine einzelne Anfrage warten darf (zwei Sekunden, in `src/audiomuse.rs`). Der Kommentar beim Zeitlimit rechnet mit „vier Anfragen“ und setzt damit die Zahl aus der anderen Datei voraus. Wer eine der beiden Zahlen ändert, muss die andere kennen. Immerhin schlägt dann der Test in `src/limits.rs` an, der Fehler bleibt also nicht unbemerkt. Außerdem kennt die Auswahl einen Fall für das Radio, den kein Aufrufer je nutzt: Das Radio wählt keine Songs aus. Vorschlag: Die Zahl der ausgewählten Songs je Art von Aufruf neben das Zeitlimit derselben Art legen und den ungenutzten Radio-Fall streichen. Aufwand klein. Risiko gering, der Zeittest stützt den Umbau. Beleg: `src/picks.rs:9`, `src/picks.rs:11`, `src/picks.rs:60`, `src/audiomuse.rs:16`, `src/audiomuse.rs:18`, `src/limits.rs:50`.

### 5. Die Tests laden dieselben Beispielantworten an vielen Stellen, und zwei Hilfen haben verwechselbare Namen.
Die gespeicherten Antworten eines echten Servers in `tests/fixtures/` werden in fünf Dateien einzeln eingelesen, an 16 Stellen. In `src/radio.rs` geschieht das zweimal für dieselbe Datei. Wird eine Beispielantwort umbenannt oder kommt eine neue Art dazu, sind viele Stellen anzufassen. Außerdem hat der nachgebaute Server für die Tests zwei Hilfen namens `artist` und `artist_of`. Die erste legt den Künstler eines Songs fest, die zweite die Songs eines Künstlers. Die Namen sagen das nicht. Vorschlag: Die Beispielantworten einmal in `src/testing.rs` einlesen und die beiden Hilfen nach dem benennen, was sie festlegen. Aufwand klein, betrifft nur Tests. Risiko gering. Beleg: `src/radio.rs:38`, `src/radio.rs:70`, `src/actions.rs:123`, `src/panel.rs:109`, `src/limits.rs:18`, `src/audiomuse.rs:313`, `src/testing.rs:48`, `src/testing.rs:66`.

## Seit dem letzten Audit
Dies ist das erste Audit dieses Repos. Es gibt keine früheren Funde, die behoben, offen oder abgelehnt sein könnten.
