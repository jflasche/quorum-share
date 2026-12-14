# Digitaler Notfallordner

Ein kleines Werkzeug, mit dem wichtige persönliche Informationen den mir
nächsten Menschen zugänglich gemacht werden können, falls mir etwas
zustößt, ohne dass in der Zwischenzeit eine einzelne Person darauf
zugreifen kann.

Die Begriffe sind in [GLOSSARY.de.md](GLOSSARY.de.md) definiert. English version:
[README.md](../README.md).

## Motivation

Im Laufe eines Lebens sammeln sich viele Informationen an, die plötzlich
wichtig werden, wenn ich sie nicht mehr selbst geben kann:

- Details zu Lebensversicherungen
- Bankkonten und andere finanzielle Informationen
- Versicherungen, Verträge und laufende Verpflichtungen
- Abonnements und Online-Konten
- wichtige Kontakte
- der Aufbewahrungsort wichtiger Dokumente
- persönliche Notizen und Hinweise für meine Familie

Vieles davon ist schwer zu finden oder nur mir bekannt. Im Ernstfall
müsste meine Familie suchen, raten und herumtelefonieren, und das zum
denkbar schlechtesten Zeitpunkt.

Die naheliegende Lösung ist, alles an einem Ort aufzuschreiben. Aber ein
solches Dokument gehört genau zu den Dingen, die nicht offen herumliegen
sollten. Es enthält sensible Daten, und ich möchte nicht, dass eine
einzelne Person, sei es ein Familienmitglied, ein Freund oder ein Dieb, es
allein lesen kann.

Dieses Projekt ist meine Antwort auf dieses Problem:

1. Alle Informationen werden in einem **verschlüsselten Ordner**
   gesammelt.
2. Der Schlüssel wird in **Shares** aufgeteilt und an mehrere
   vertrauenswürdige Personen verteilt.
3. Nur wenn **genügend von ihnen zusammenkommen**, kann der Ordner
   geöffnet werden.

Letztlich geht es um Seelenfrieden. Ich möchte, dass den Menschen, die mir
am Herzen liegen, in einer ohnehin schwierigen Situation unnötige
Schwierigkeiten erspart bleiben.

## Die Idee in Kürze

- Der Notfallordner wird mit einem Secret (empfohlen: ein langes zufälliges Passwort) verschlüsselt,
  und zwar mit einem externen Verschlüsselungswerkzeug deiner Wahl
  (Vorschlag: 7-Zip). Die Werkzeuge dieses Projekts teilen das Secret nur auf
  und rekonstruieren es; sie packen und verschlüsseln nichts.
- Das Secret wird mit einem `(t, n)`-Schwellenwertverfahren auf `n`
  Teilnehmer aufgeteilt.
- Jede Gruppe von **mindestens `t`** Teilnehmern kann das Secret
  rekonstruieren.
- Jede Gruppe von **weniger als `t`** Teilnehmern erfährt nichts darüber.
- Der verschlüsselte Ordner kann an mehreren Orten frei gespeichert und
  gesichert werden. Ohne das Secret ist er nutzlos.

## Das Secret-Sharing-Verfahren

Dieses Projekt verwendet **nicht** Shamirs Secret Sharing, sondern ein
einfaches kombinatorisches Verfahren auf Basis von XOR:

1. Für jede Kombination von `t` Teilnehmern aus `n` wird ein **Share-Set**
   erzeugt. Es gibt `C(n, t)` Share-Sets.
2. Jedes Share-Set wird unabhängig erzeugt: `t - 1` Shares stammen aus
   einem kryptografisch sicheren Zufallszahlengenerator, und der letzte
   Share ist das Secret, per XOR mit allen anderen verknüpft.
3. Jeder Teilnehmer erhält einen Share aus jedem Share-Set, zu dem er
   gehört, alle zusammen in einer **Share-Datei**.

Die Wiederherstellung braucht nichts als XOR: Beliebige `t` Teilnehmer
besitzen alle `t` Shares eines gemeinsamen Sets, und deren XOR ergibt das
Secret.

Weil jedes Set unabhängig erzeugt wird und alle seine `t` Shares braucht,
besitzt eine Gruppe von weniger als `t` Teilnehmern nie ein vollständiges
Set. Jedes unvollständige Set ist ein gleichverteilter Zufallswert. Das
Kombinieren unvollständiger Sets verschiedener Teilnehmer hilft nicht, da
die Sets voneinander unabhängig sind. Das ist informationstheoretische
Sicherheit, vorausgesetzt der Zufallszahlengenerator ist sicher.

Der Grund für dieses Verfahren ist die **langfristige
Wiederherstellbarkeit**: Der Wiederherstellungsschritt ist so einfach,
dass ihn jeder in wenigen Zeilen in jeder Programmiersprache
nachbauen kann, auch wenn diese Werkzeuge nicht mehr existieren. Siehe
[FORMAT.de.md](FORMAT.de.md).

### Beispiel: 3 von 5

| Eigenschaft                    | Wert |
|--------------------------------|------|
| Teilnehmer `n`                 | 5    |
| Schwellenwert `t`              | 3    |
| Share-Sets `C(5, 3)`           | 10   |
| Shares pro Teilnehmer `C(4, 2)`| 6    |

### Abwägung: Wachstum

Die Anzahl der Shares wächst schnell mit `n` und `t`:

| `(t, n)` | Share-Sets | Shares pro Teilnehmer |
|----------|-----------:|----------------------:|
| 2 von 3  | 3          | 2                     |
| 3 von 5  | 10         | 6                     |
| 3 von 6  | 20         | 10                    |
| 4 von 7  | 35         | 20                    |
| 5 von 9  | 126        | 70                    |

Für den vorgesehenen Zweck, eine Handvoll Teilnehmer, spielt das keine
Rolle. Für große Gruppen wäre ein anderes Verfahren besser geeignet.

## Auswahl der Teilnehmer

Die Auswahl der Personen, die einen Share erhalten, ist eine bewusste und
persönliche Entscheidung. Dieses Projekt schreibt weder vor, wer
ausgewählt wird, noch, wie viele Familienmitglieder und Freunde beteiligt
sein sollen.

Überlegenswert:

- **Vertrauen:** Jede Gruppe von `t` Teilnehmern kann alles lesen.
- **Erreichbarkeit:** Genügend Teilnehmer sollten auch in vielen Jahren
  noch realistisch erreichbar sein.
- **Unabhängigkeit:** Die Teilnehmer sollten nicht alle im selben Haushalt
  leben, damit nicht mehrere Shares gleichzeitig verloren gehen.
- **Verständnis:** Jeder Teilnehmer sollte wissen, warum er einen Stick
  besitzt und was er damit tun soll.

Die Auswahl der Teilnehmer sowie die Werte von `n` und `t` hängen von den
persönlichen Umständen ab und sind bewusst nicht Teil der Software.

### Auffinden der Teilnehmer untereinander

Die Share-Dateien enthalten keine Informationen über die anderen
Teilnehmer. Ein verlorener oder gestohlener Stick verrät daher nichts
darüber, wer sonst noch eine Share-Datei besitzt. Die Teilnehmer müssen sich
vorab nicht kennen.

Wenn die Teilnehmer sich im Ernstfall finden können sollen, kannst du sie
(mit Kommentaren und Kontakthinweisen) manuell in dem persönlichen README
auflisten, das du aus `templates/README.de.txt` erstellst. Ob du das tust und
wie viel du aufschreibst, ist deine Entscheidung: Eine solche Liste ist im
Ernstfall praktisch, aber jeder, der einen Stick findet, kann sie lesen.

## So funktioniert es

### Den Notfallordner erstellen

1. Alle relevanten Dokumente und Informationen zusammentragen.
2. Das Secret wählen. Es kann ein beliebiger Text (zum Beispiel ein
   Passwort) oder eine beliebige Datei sein. Empfohlen: ein langes
   zufälliges Passwort. Die Aufteilungsseite erzeugt eines für dich, ein
   Passwortmanager tut es auch.
3. Den Notfallordner mit einem externen Verschlüsselungswerkzeug deiner
   Wahl verschlüsseln, wobei das Secret das Passwort ist (Vorschlag: 7-Zip,
   siehe „Den Notfallordner verschlüsseln“ unten). Die Werkzeuge dieses Projekts
   packen und verschlüsseln nicht.
4. Das Secret in Share-Sets und Shares aufteilen und pro Teilnehmer eine
   Share-Datei schreiben. Das geht nur mit der
   Aufteilungsseite [split.html](../split.html): im Webbrowser öffnen, Secret
   und die Zahlen `n` und `t` eingeben und die Share-Dateien
   herunterladen. Sie prüft ihr Ergebnis, bevor sie den Download anbietet.
5. Jede Share-Datei auf einen eigenen USB-Stick kopieren, zusammen mit dem
   verschlüsselten Ordner (zum Beispiel `emergency-folder.7z`), der
   Wiederherstellungsseite `recover.html` und einer persönlich angepassten
   Kopie von `templates/README.de.txt` und `templates/RECOVER.de.txt` (siehe
   „Vorlagen“ unten), und dem jeweiligen Teilnehmer übergeben.
6. Den verschlüsselten Ordner (sowie eine Kopie dieser Dokumentation und
   der Wiederherstellungsseite) zusätzlich an anderen unabhängigen
   Orten speichern, zum Beispiel in einem Cloud-Speicher. Dort kann eine
   aktualisierte Version abgelegt werden. Das persönliche README nennt
   diese Orte.
7. Das Secret an einem sicheren Ort aufbewahren, zum Beispiel in einem
   Passwortmanager. Ohne das Secret kannst du keine aktualisierte Version
   des verschlüsselten Ordners anlegen, ohne neue Share-Dateien an alle
   Teilnehmer zu verteilen. Alle unverschlüsselten Kopien der Informationen
   sicher löschen.

### Den Notfallordner verschlüsseln (ein Vorschlag)

Wie der Notfallordner gepackt und verschlüsselt wird, ist nicht Teil dieses
Programms. Jedes Werkzeug, das einen Ordner mit einem Passwort verschlüsselt,
genügt. Ein Vorschlag ist [7-Zip](https://www.7-zip.org/): Es ist frei,
quelloffen, für viele Systeme verfügbar, und sein 7z-Format mit
AES-256-Verschlüsselung lässt sich von mehreren Programmen öffnen. Zum
Beispiel:

```
7z a -t7z -mhe=on emergency-folder.7z <Ordner>
```

`-mhe=on` verschlüsselt auch die Dateinamen. 7-Zip fragt nach dem Passwort,
das ist das Secret (ein Text-Secret, siehe [FORMAT.de.md](FORMAT.de.md),
Abschnitt 6). Einzelheiten und Alternativen bleiben dir überlassen; das ist
eine Empfehlung, keine Vorgabe. Bewahre eine Kopie des Installationsprogramms
des verwendeten Werkzeugs auf, damit der Ordner später entschlüsselt werden
kann.

### Den Notfallordner wiederherstellen

Die Wiederherstellung hat zwei Teile: Die Wiederherstellungsseite
rekonstruiert das Secret aus den Share-Dateien von mindestens `t`
Teilnehmern, und das Verschlüsselungswerkzeug entschlüsselt damit den
verschlüsselten Ordner.

Die Wiederherstellungsseite ist die Datei [recover.html](../recover.html). Sie
öffnet sich in jedem Webbrowser, funktioniert offline und braucht keine
Installation, die Teilnehmer müssen also keine Kommandozeile benutzen. Das
ist Absicht: Eine einfache HTML-Datei mit einfachem JavaScript, ohne
Bibliotheken und ohne Netzwerkzugriff, lässt sich voraussichtlich noch in
Jahrzehnten öffnen, wenn ein kompiliertes Programm für heutige
Betriebssysteme längst nicht mehr läuft. Als Rückfallebene können technisch versierte
Teilnehmer das Secret auch ohne die Seite rekonstruieren, mit Hilfe der
Beschreibung in [FORMAT.de.md](FORMAT.de.md) und der Referenzimplementierungen
[recover.py](../recovery_ref/python/recover.py) (Python) und
[recover.rs](../recovery_ref/rust/recover.rs) (Rust).

#### Anleitung für Teilnehmer

Diese Schritte sind allgemein gehalten. Eine Fassung zum Ablegen auf den
USB-Sticks, mit Platz für persönliche Angaben und Hinweise, ist
[templates/RECOVER.de.txt](../templates/RECOVER.de.txt).

1. **Die Share-Dateien von mindestens `t` Teilnehmern zusammentragen** (`t`
   steht in jeder Share-Datei in der Zeile `threshold:`). Es ist egal,
   welche.
2. **Das Secret zusammensetzen.** [recover.html](../recover.html) im
   Webbrowser öffnen und die Share-Dateien laden. Sobald genug Share-Dateien
   geladen sind, zeigt die Seite das Secret an. Es mit der Schaltfläche
   „Kopieren“ kopieren.
3. **Den verschlüsselten Ordner öffnen** mit dem Verschlüsselungswerkzeug
   (zum Beispiel 7-Zip), das Secret einfügen, wenn nach dem Passwort gefragt
   wird, und den Inhalt entpacken.

Wenn etwas schiefgeht:

| Meldung oder Problem                          | Was zu tun ist |
|-----------------------------------------------|----------------|
| „Not enough share files“                      | Es werden mehr Sticks gebraucht. Frage weitere Teilnehmer. |
| „Share files do not belong together“          | Sticks aus verschiedenen Ordnern wurden vermischt. Nutze nur zusammengehörige. |
| „Duplicate share file“                        | Derselbe Stick wurde zweimal geladen. Lade jeden Stick nur einmal. |
| Das Werkzeug meldet „Falsches Passwort“ oder „Datenfehler“ | Füge das Secret noch einmal genau ein. Hilft das nicht, ist vielleicht eine Share-Datei beschädigt: Wiederhole Schritt 4 mit anderen Sticks. Probiere auch eine andere Kopie oder Version des verschlüsselten Ordners. |
| Ein Stick lässt sich nicht lesen              | Bitte einen anderen Teilnehmer um seinen Stick. |
| `recover.html` öffnet sich nicht oder zeigt nichts | Öffne sie mit einem anderen Browser (Firefox, Chrome, Edge, Safari) oder auf einem anderen Computer. Technisch versierte Teilnehmer können stattdessen [FORMAT.de.md](FORMAT.de.md) und die Referenzimplementierungen nutzen. |

## Dokumentation

| Datei                                        | Zweck                                                              |
|----------------------------------------------|--------------------------------------------------------------------|
| [README.de.md](README.de.md)                 | Motivation und Konzept (diese Datei)                               |
| [split.html](../split.html)                  | Offline-Aufteilungsseite für die Person, die den Ordner anlegt: erstellt die Share-Dateien im Webbrowser |
| [recover.html](../recover.html)              | Offline-Wiederherstellungsseite: im Webbrowser öffnen, um das Secret zusammenzusetzen |
| [recover.py](../recovery_ref/python/recover.py) | Referenzimplementierung der Wiederherstellung in Python (nur Standardbibliothek) |
| [recover.rs](../recovery_ref/rust/recover.rs) | Zweite, unabhängige Referenzimplementierung der Wiederherstellung in Rust (nur Standardbibliothek, Bauen mit `rustc`) |
| [FORMAT.de.md](FORMAT.de.md)                 | Vollständige technische Spezifikation aller Dateiformate           |
| [GLOSSARY.de.md](GLOSSARY.de.md)             | Definition der in allen Dokumenten verwendeten Begriffe            |
| [templates/README.de.txt](../templates/README.de.txt)     | Beispieltext für die USB-Sticks: persönliche Erklärung, optionale Liste der Teilnehmer |
| [templates/RECOVER.de.txt](../templates/RECOVER.de.txt)   | Beispiel einer Wiederherstellungsanleitung zum Anpassen und Ablegen auf jedem USB-Stick |

### Vorlagen

`templates/README.de.txt` und `templates/RECOVER.de.txt` sind Beispiele. Kopiere sie,
ersetze alles, was mit `[[ ... ]]` markiert ist, durch deinen eigenen Text
und lege das Ergebnis auf den USB-Stick jedes Teilnehmers (als
`README.txt` und `RECOVER.txt`). Dateien für die USB-Sticks sind absichtlich einfache
`.txt`-Dateien: Ein Doppelklick öffnet sie in jedem Texteditor, ohne dass etwas
installiert werden muss. Die Dokumentation in diesem Repository verwendet
`.md`. Der Stick jeder Person kann
individuell angepasst werden, etwa mit einer persönlichen Nachricht.
`templates/README.de.txt` enthält außerdem einen optionalen Abschnitt, in dem du
alle Teilnehmer manuell auflisten und kommentieren kannst.

## Verwendung

Die Werkzeuge heißen `quorum-share`. Beide Schritte laufen im Webbrowser, es
muss nichts installiert werden:

- **Anlegen:** [split.html](../split.html) in einem Webbrowser öffnen.
- **Wiederherstellen:** [recover.html](../recover.html) in einem Webbrowser
  öffnen.

Beide Seiten sind einzelne Dateien ohne Bibliotheken und ohne
Netzwerkzugriff. Sie schreiben und lesen genau das Format aus
[FORMAT.de.md](FORMAT.de.md).

## Ähnliche Projekte und Hintergrund

Es gibt ähnliche Projekte: Werkzeuge, mit denen mehrere Personen geschützte
Informationen gemeinsam öffnen können, teils ebenfalls als Offline-Webseite.
Sie nutzen meist Shamir's Secret Sharing und verschlüsseln die Daten oft
selbst. Dieses Projekt unterscheidet sich in einigen Punkten:

- Es verwendet ein kombinatorisches XOR-Verfahren mit einem Share-Set pro
  Gruppe von `t` Teilnehmern. Es braucht keine Mathematik außer XOR, eignet
  sich aber nur für kleine Gruppen, weil die Zahl der Share-Sets schnell
  wächst (siehe die Grenze unter „Einschränkungen“).
- Die Dateiformate sind ausführlich dokumentiert, sodass sich das Secret
  auch von Hand rekonstruieren lässt, und es gibt zwei kleine, unabhängige
  Referenzimplementierungen.
- Die Werkzeuge packen und verschlüsseln nicht. Jedes beliebige
  Verschlüsselungswerkzeug kann verwendet werden.

Ursprünglich wollte ich ein vollständiges Programm in Rust schreiben. Nach
Diskussionen mit der KI habe ich mich wegen der Einfachheit und
Langlebigkeit für die jetzige Lösung entschieden: Einfache HTML-Dateien mit
JavaScript laufen voraussichtlich noch in Jahrzehnten, ein kompiliertes
Programm dagegen eher nicht, und sie lassen sich ohne Kommandozeile
benutzen.

Vieles in diesem Projekt, auch die Dokumentation und die Werkzeuge, ist mit
Hilfe von KI entstanden. Bitte prüfe Code und Dokumentation selbst, bevor du
dich bei etwas Wichtigem darauf verlässt.

## Einschränkungen und wichtige Hinweise

- Die Anzahl der Share-Sets `C(n, t)` ist auf 3500 begrenzt, damit die
  Share-Dateien klein bleiben. Zum Beispiel funktionieren `n = 14, t = 7`
  (3432) und `n = 15, t = 5` (3003), `n = 15, t = 7` (6435) nicht.
- Das Verfahren schützt den Schlüssel vor weniger als `t` Teilnehmern. Es
  schützt **nicht** vor `t` Teilnehmern, die gemeinsam handeln wollen.
- Shares sind nicht authentifiziert. Ein beschädigter oder manipulierter
  Share führt zu einem falschen Secret, was beim Entschlüsseln des Ordners
  auffällt. Die vor der Rekonstruktion durchgeführten Prüfungen stehen in
  [FORMAT.de.md](FORMAT.de.md).
- Verlieren mehr als `n - t` Teilnehmer ihre Share-Datei, ist das Secret
  endgültig verloren. Die Sticks regelmäßig prüfen und bei Bedarf
  erneuern.
- Secret Sharing ersetzt weder Backups noch den sorgfältigen Umgang mit
  entschlüsselten Daten noch die Pflege der Informationen.

## Dauerhaft funktionsfähig halten

- Die USB-Sticks und Backups regelmäßig prüfen (alle 1-2 Jahre).
- Das gesamte Wiederherstellungsverfahren mit den echten Dateien testen.
- Die Informationen im Ordner aktuell halten. Wenn sie sich ändern, einen
  neuen verschlüsselten Ordner erstellen und die Kopien auf den USB-Sticks
  und an den anderen Orten ersetzen. Das Datum der aktuellen Version im
  persönlichen README vermerken.
- Wird dasselbe Secret erneut verwendet, bleiben die vorhandenen Sticks
  gültig. Wird ein neues Secret erzeugt, müssen alle Sticks ersetzt werden.
- Diese Dokumentation und den Quellcode zusammen mit dem verschlüsselten
  Ordner aufbewahren.
- Eine unabhängige, minimale Referenzimplementierung der Wiederherstellung
  aufbewahren (siehe [recover.py](../recovery_ref/python/recover.py) und
  [recover.rs](../recovery_ref/rust/recover.rs)) und bei
  jeder Prüfung der Sticks `recover.html` in einem aktuellen Browser
  öffnen.
- Eine Kopie des Installationsprogramms des Verschlüsselungswerkzeugs (zum
  Beispiel 7-Zip) zusammen mit der Wiederherstellungsseite aufbewahren
  und die Version notieren.

## Lizenz

Dieses Projekt steht unter der [MIT-Lizenz](../LICENSE) (der Lizenztext ist englisch).
