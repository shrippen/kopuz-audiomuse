# Code-Audit kopuz-audiomuse, 2026-11-29, Stand 4e72a45

## Urteil
Das Repo ist gut wartbar, besser als beim ersten Audit am selben Tag. Alle fünf Funde von damals sind behoben, jeder in einem eigenen PR (#3 bis #7). Die Berechnung der ähnlich klingenden Songs gibt es jetzt nur noch einmal, und ein Test prüft, dass die Namen im Manifest zu den Namen im Code passen. Alle 47 Tests laufen durch (vorher 42), und der Code hält sich an den Aufbau, den `ARCHITECTURE.md` beschreibt. Übrig sind zwei kleine Funde.

## Kennzahlen
| | letztes Audit | jetzt |
|---|---|---|
| Quelldateien | 10 Rust-Dateien (die Strukturprüfung zählt 14 Dateien, mit Skripten und Werkzeug) | 11 Rust-Dateien (die Strukturprüfung zählt 15 Dateien); neu ist der Manifest-Test `src/manifest.rs` |
| Einträge in der Bestandsliste | 0 | 0 |
| größte Datei (Zeilen) | 505 (`src/audiomuse.rs`) | 489 (`src/audiomuse.rs`, davon gut 180 Zeilen Tests) |
| längste Funktion (Zeilen) | 58 (`panel::render`) | 55 (`panel::render`) |

## Funde

### 1. Der Zeittest nennt Aktionen und Panel mit eigenen Namen statt mit denen aus dem Code.
Seit dem letzten Audit gibt es im Code genau eine Stelle für jeden Namen einer Aktion und des Panels, und ein Test vergleicht sie mit dem Manifest. Ein Test blieb dabei außen vor: Der Test, der prüft, dass jeder Aufruf innerhalb der Zeitgrenzen von kopuz bleibt, schreibt die Namen „describe“, „sound“, „alikes“ und „sounds-like“ noch einmal von Hand hin. Wer eine Aktion umbenennt, ändert das Manifest und die eine Stelle im Code. Dann schlägt der Zeittest fehl, und er muss eine dritte Stelle suchen und von Hand nachziehen. Unbemerkt bleibt der Fehler nicht, die Umbenennung kostet aber einen Schritt mehr als nötig. Vorschlag: Der Zeittest nimmt die Namen aus dem Code, so wie es der Manifest-Test schon tut. Aufwand klein, nur Tests. Risiko gering. Beleg: `src/limits.rs:51`, `src/limits.rs:60`, `src/limits.rs:64`, `src/limits.rs:65`, `src/limits.rs:66`, `src/actions.rs:9`, `src/actions.rs:10`, `src/actions.rs:11`, `src/panel.rs:13`.

### 2. Das Panel wählt seine Stellvertreter-Songs zweimal aus, und nur Zufall hält beide Auswahlen gleich.
Für ein Album oder einen Künstler wählt das Panel „Sounds like“ zwei Songs aus, die für den Rest stehen. Bei diesen Songs fragt es den Server, welche Genres und Stimmungen er hört. Danach ruft es die gemeinsame Suche nach ähnlich klingenden Songs auf, und die wählt aus derselben Liste noch einmal zwei Songs aus. Heute sind es dieselben zwei Songs, weil beide Stellen dieselbe Regel mit derselben Zahl benutzen. Das hält aber nichts fest, und kein Test prüft es. Ein Beispiel: Jemand ändert die Suche so, dass sie Songs überspringt, die der Server noch nicht kennt. Dann beschreibt das Panel andere Songs als die, nach deren Klang es Ähnliches sucht, und keiner merkt es. Vorschlag: Das Panel wählt einmal aus und gibt diese Songs an die Suche weiter; die Aktion wählt dann ebenfalls selbst aus. Aufwand klein. Risiko mittel: Panel und Suche haben Tests, aber keiner prüft, dass beide Teile dieselben Songs befragen; ein solcher Test sollte zuerst kommen. Beleg: `src/panel.rs:61`, `src/panel.rs:65`, `src/panel.rs:72`, `src/picks.rs:76`.

## Seit dem letzten Audit
Der Eigentümer hat keinen Fund abgelehnt. Alle fünf Funde des ersten Audits sind behoben:

1. **Die ähnlich klingenden Songs wurden an zwei Stellen berechnet:** behoben in PR #7. Aktion und Panel rufen jetzt dieselbe Funktion `picks::sound_alikes` auf. Geblieben ist, dass das Panel zwei Songs befragt und der Knopf „Play sound-alikes“ vier. Die Liste im Panel kann deshalb andere Songs zeigen als die, die der Knopf dann abspielt. Das ist jetzt Absicht: Beide Zahlen haben einen Namen und eine Begründung, die Zeitgrenzen von kopuz (`src/audiomuse.rs:16`, `src/audiomuse.rs:22`).
2. **Namen aus dem Manifest standen ungeprüft ein zweites Mal im Code:** behoben in PR #3. `src/manifest.rs` prüft Aktionen, Panel und Einstellungen. Ein Test im Panel prüft außerdem die Aufschrift des Knopfs (`src/panel.rs:204`). Ein Rest davon ist Fund 1.
3. **„Sound“ und „profile“ hießen zwei verschiedene Dinge:** behoben in PR #5. Die Beschreibung eines Albumklangs heißt jetzt `src/blurb.rs` mit der Funktion `blurb`.
4. **Das Zeitbudget des Panels war auf zwei Dateien verteilt:** behoben in PR #6. Die Zahl der befragten Songs steht jetzt neben dem Zeitlimit derselben Art von Aufruf in `src/audiomuse.rs`. Der ungenutzte Fall für das Radio ist gestrichen.
5. **Die Tests luden dieselben Beispielantworten an vielen Stellen, und zwei Hilfen hatten verwechselbare Namen:** behoben in PR #4. Die Beispielantworten werden einmal in `src/testing.rs` eingelesen, und die Hilfen heißen jetzt `track_artist` und `artist_songs`.
