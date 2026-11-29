# Code-Audit kopuz-audiomuse, 2026-11-29, Stand c6f4e33

## Urteil
Das Repo ist gut wartbar und etwas besser als beim letzten Audit: Die beiden Funde von damals sind in PR #10 und #11 behoben, und PR #12 hat zwei Lücken in den Tests geschlossen. Alle 48 Tests laufen durch (vorher 47). Die Strukturprüfung meldet keine Überschreitung, und der Code hält sich an den Aufbau, den `ARCHITECTURE.md` beschreibt. Offen sind zwei kleine Funde. Beide betreffen Werte, die von Hand an mehreren Stellen gleich gehalten werden müssen, und der erste ist für das Release 0.1.1 wichtig.

## Kennzahlen
| | letztes Audit | jetzt |
|---|---|---|
| Quelldateien | 11 Rust-Dateien (die Strukturprüfung zählt 15 Dateien) | 11 Rust-Dateien (die Strukturprüfung zählt 15 Dateien) |
| Einträge in der Bestandsliste | 0 | 0 |
| größte Datei (Zeilen) | 489 (`src/audiomuse.rs`) | 489 (`src/audiomuse.rs`, davon gut 180 Zeilen Tests) |
| längste Funktion (Zeilen) | 55 (`panel::render`) | 55 (`panel::render`) |

## Funde

### 1. Die Versionsnummer steht an zwei Stellen, und nichts prüft, dass beide gleich sind.
Die Nummer der Version steht einmal im Manifest, das kopuz liest, und einmal in der Bauanleitung für Rust. Eine dritte Kopie in der Liste der Abhängigkeiten zieht das Bauwerkzeug selbst nach. Beim Release prüft das Skript nur, ob das Tag zum Manifest passt. Wer für 0.1.1 nur das Manifest erhöht, bekommt ein Release, dessen Bauanleitung noch 0.1.0 sagt, und kein Test meldet das. Jedes Release muss also daran denken, beide Stellen zu ändern. Vorschlag: Ein Test neben dem Manifest-Test vergleicht die Version des Manifests mit der Version, die Rust beim Bauen kennt, so wie die Namen schon verglichen werden. Aufwand klein, nur ein Test. Risiko gering. Beleg: `kopuz-plugin.toml:3`, `Cargo.toml:23`, `Cargo.lock:200`, `scripts/index-entry.py:62`, `src/manifest.rs:36`.

### 2. Ob eine neue Aktion in der Zeitgrenze bleibt, prüft der Zeittest nur, wenn jemand daran denkt, sie dort einzutragen.
Der Zeittest prüft, dass jede Aktion innerhalb der Zeitgrenze von kopuz fertig wird. Er tut das aber nur für die Aktionen, die in seiner eigenen Liste stehen. Bei einer neuen Aktion schlägt der Manifest-Test fehl, bis der Name im Code steht. Fehlt die Aktion in der Liste des Zeittests, läuft dagegen alles grün durch, und die neue Aktion ist nie gegen die Zeitgrenze geprüft. Gerade sie kann aber kopuz blockieren. Heute erinnert nur eine Zeile in `ARCHITECTURE.md` daran. Vorschlag: Der Zeittest prüft zusätzlich, dass seine Liste jede Aktion des Manifests enthält, und liest dafür die Namen so, wie der Manifest-Test es schon tut. Aufwand klein, nur Tests. Risiko gering. Beleg: `src/limits.rs:63`, `src/limits.rs:64`, `src/limits.rs:73`, `src/manifest.rs:15`, `src/manifest.rs:38`, `ARCHITECTURE.md:75`.

## Seit dem letzten Audit
Der Eigentümer hat keinen Fund abgelehnt. Beide Funde des letzten Audits sind behoben:

1. **Der Zeittest nannte Aktionen und Panel mit eigenen Namen:** behoben in PR #10. Der Zeittest nimmt jetzt die Namen aus dem Code (`src/limits.rs:54`, `src/limits.rs:66`, `src/limits.rs:70`, `src/limits.rs:71`, `src/limits.rs:72`). PR #12 hat danach auch den Panel-Test umgestellt, der den Namen der Aktion noch von Hand schrieb (`src/panel.rs:138`). Ein verwandter Rest ist Fund 2: Die Namen stimmen jetzt, aber nichts prüft, ob die Liste vollständig ist.
2. **Das Panel wählte seine Stellvertreter-Songs zweimal aus:** behoben in PR #11. Das Panel wählt einmal aus und gibt genau diese Songs an die gemeinsame Suche weiter (`src/panel.rs:61`, `src/panel.rs:72`). Die Aktion wählt ihre Songs selbst aus (`src/actions.rs:85`). Ein Test prüft, dass das Panel die Songs beschreibt, von denen aus es sucht (`src/panel.rs:192`). PR #12 hat außerdem den Test der Suche geschärft, damit er zeigt, welche Songs weggelassen werden (`src/picks.rs:136`).

PR #13 baut gegen den aktuellen Stand von kopuz. Am Aufbau ändert er nichts.
