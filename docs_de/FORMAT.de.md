# Spezifikation der Dateiformate

Dieses Dokument beschreibt alle Datenformate und Algorithmen des Digitalen
Notfallordners so detailliert, dass die Wiederherstellung unabhängig von den ursprünglichen Werkzeugen in jeder beliebigen Programmiersprache neu
implementiert werden kann. Die Begriffe sind in
[GLOSSARY.de.md](GLOSSARY.de.md) definiert.

Die Schlüsselwörter MUSS, SOLLTE und KANN (MUST, SHOULD, MAY) werden wie in
RFC 2119 verwendet.

## 1. Überblick

| Artefakt              | Beschreibung                                                  |
|-----------------------|---------------------------------------------------------------|
| Secret                | Beliebiger Bytestring (ein Text oder eine Binärdatei), dient als Passwort des Verschlüsselungswerkzeugs |
| Share                 | Bytestring in der Länge des Secrets                           |
| Share-Set             | `t` Shares, deren XOR das Secret ergibt                       |
| Share-Datei           | Textdatei mit allen Shares eines Teilnehmers                  |
| Verschlüsselter Ordner| Der Notfallordner, mit dem Secret von einem externen Verschlüsselungswerkzeug verschlüsselt |

## 2. Secret-Sharing-Verfahren

### 2.1 Parameter

- `n`: Anzahl der Teilnehmer
- `t`: Schwellenwert, die Mindestanzahl benötigter Teilnehmer
  (`2 <= t <= n`)
- `S`: das Secret, ein Bytestring beliebiger Länge: die Bytes einer
  Binärdatei oder die UTF-8-Bytes eines Textes (zum Beispiel eines
  Passworts)

Alle Shares MÜSSEN genau die Länge von `S` haben. Implementierungen DÜRFEN
NICHT von einer festen Länge ausgehen. Die Länge der Shares verrät daher die
Länge des Secrets.

### 2.2 Share-Sets

Für jede Kombination von `t` Teilnehmern aus `n` wird ein Share-Set
erzeugt. Die Anzahl der Share-Sets beträgt:

```
N = n! / (t! * (n - t)!)
```

Jeder Teilnehmer gehört zu `C(n-1, t-1)` Share-Sets und erhält entsprechend
viele Shares.

### 2.3 Erzeugung eines Share-Sets

Für jedes Share-Set, unabhängig von allen anderen Sets:

1. `t - 1` Shares `S_1 ... S_(t-1)` aus einem kryptografisch sicheren
   Zufallszahlengenerator (CSPRNG des Betriebssystems) ziehen. Jeder hat
   die Länge von `S`.
2. Den letzten Share berechnen:

```
S_t = S xor S_1 xor S_2 xor ... xor S_(t-1)
```

3. Jedem der `t` Teilnehmer der Kombination einen Share zuweisen. Die
   Reihenfolge der Zuweisung spielt keine Rolle, da XOR kommutativ ist.
4. Dem Set eine neue `share_set_id` (UUIDv4) und jedem Share eine neue
   `share_id` (UUIDv4) zuweisen.

Daraus folgt:

```
S = S_1 xor S_2 xor ... xor S_t
```

Zufällige Shares DÜRFEN NICHT zwischen Share-Sets wiederverwendet werden.

### 2.4 Sicherheitseigenschaften

- Eine Gruppe von mindestens `t` Teilnehmern besitzt immer alle `t` Shares
  mindestens eines Sets: des Sets, das zu irgendwelchen `t` Teilnehmern der
  Gruppe gehört.
- Eine Gruppe von weniger als `t` Teilnehmern besitzt nie ein vollständiges
  Set. Jedes unvollständige Set besteht aus gleichverteilten Zufallswerten,
  die von `S` unabhängig sind. Weil alle Sets unabhängig erzeugt werden,
  verrät auch das Kombinieren unvollständiger Sets nichts über `S`.
- Die Sicherheit beruht auf der Qualität des Zufallszahlengenerators und
  auf der unabhängigen Erzeugung aller zufälligen Shares.

### 2.5 Durchgerechnetes Beispiel (n = 3, t = 2)

Das Secret hat hier zur besseren Lesbarkeit nur 4 Bytes. Echte Secrets
können beliebig lang sein.

```
S = A1 B2 C3 D4
```

Es gibt `C(3, 2) = 3` Share-Sets:

| Set | Teilnehmer | Share 1       | Share 2 (= S xor Share 1) |
|-----|------------|---------------|---------------------------|
| A   | 1, 2       | 0F 1E 2D 3C   | AE AC EE E8               |
| B   | 1, 3       | 5A 5A 5A 5A   | FB E8 99 8E               |
| C   | 2, 3       | 01 02 03 04   | A0 B0 C0 D0               |

Jeder Teilnehmer besitzt `C(2, 1) = 2` Shares:

| Teilnehmer | Shares                                |
|------------|---------------------------------------|
| 1          | A: `0F 1E 2D 3C`, B: `5A 5A 5A 5A`   |
| 2          | A: `AE AC EE E8`, C: `01 02 03 04`    |
| 3          | B: `FB E8 99 8E`, C: `A0 B0 C0 D0`    |

Die Teilnehmer 1 und 2 teilen sich Set A und berechnen
`0F 1E 2D 3C xor AE AC EE E8 = A1 B2 C3 D4`. Teilnehmer 1 allein kann kein
Set vervollständigen.

In den Share-Dateien werden die Share-Daten als Base64 dieser Bytes
gespeichert (siehe 3.4). Base64 dient nur zum Speichern der Shares; das
Secret selbst hat keine Kodierung.

## 3. Share-Datei

Jeder Teilnehmer erhält eine Share-Datei. Es ist eine reine Textdatei.

### 3.1 Allgemeine Regeln

- Kodierung: UTF-8.
- Die Datei ist zeilenorientiert. Zeilen enden mit LF (`\n`); CRLF
  (`\r\n`) MUSS ebenfalls akzeptiert werden.
- Jede Zeile besteht aus Feldern, die durch einen Doppelpunkt (`:`)
  getrennt sind.
- Leere Zeilen werden ignoriert.

### 3.2 Aufbau

Die Datei besteht aus zwei Teilen, in dieser Reihenfolge:

1. dem Header (4 Zeilen)
2. den Shares (eine Zeile pro Share)

Beispiel (die Share-Datei von Teilnehmer 1 des Beispiels aus 2.5):

```
format_version:1
share_file_id:77e7b811-e9ae-4f60-a113-3b05d5424263
secret_id:6d459b0b-29cd-4678-95b7-843cf4b9f1ef
threshold:2
c3a1e5f7-2b84-4d96-a0c1-8e5f3b7d9a21:4e8f1a2b-6c3d-4f50-9a7e-2b1c8d5f3e60:Dx4tPA==
d7b2f6a8-3c95-4ea7-b1d2-9f6a4c8e0b32:b5d2c7e9-1a48-4c36-8f0b-7e3a9d1c4f25:WlpaWg==
```

Die beiden Shares entsprechen Share-Set A (`0F 1E 2D 3C`) und Share-Set B
(`5A 5A 5A 5A`) des durchgerechneten Beispiels.

### 3.3 Header

Der Header besteht aus vier Zeilen der Form `schlüssel:wert`.

| Schlüssel       | Wert                                                                |
|-----------------|---------------------------------------------------------------------|
| `format_version` | Ganzzahl: Version dieses Dateiformats. Derzeit `1`.                |
| `share_file_id` | UUIDv4, die diese Share-Datei (und damit ihren Teilnehmer) identifiziert |
| `secret_id`     | UUIDv4, die das Secret identifiziert, zu dem alle Shares gehören    |
| `threshold`     | Ganzzahl `t`: Anzahl der Teilnehmer, die zur Rekonstruktion nötig sind |

Alle Kennungen sind UUIDv4 in ihrer kanonischen Textform (Kleinbuchstaben,
mit Bindestrichen, 36 Zeichen).

`format_version` MUSS die allererste Zeile der Datei sein, vor allen anderen
Header-Zeilen. Schreibende Implementierungen MÜSSEN die Header-Zeilen in der
Reihenfolge der Tabelle oben schreiben. Eine lesende Implementierung MUSS
eine Datei zurückweisen, deren erste Zeile nicht `format_version` ist, und
eine Datei mit einer unbekannten Version (siehe Abschnitt 9), statt sie zu
interpretieren.

Die Share-Datei enthält keine Informationen über die anderen Teilnehmer.
Eine verlorene oder gestohlene Datei verrät daher nichts darüber, wer sonst
noch einen Share besitzt. Sollen sich die Teilnehmer im Ernstfall finden
können, können sie manuell im zugehörigen README aufgelistet werden (siehe
`templates/README.de.txt`).

### 3.4 Share-Zeilen

Jede übrige nicht leere Zeile ist eine Share-Zeile mit genau drei Feldern:

```
<share_id>:<share_set_id>:<data>
```

| Feld           | Beschreibung                                                    |
|----------------|-----------------------------------------------------------------|
| `share_id`     | UUIDv4, die diesen einzelnen Share eindeutig identifiziert      |
| `share_set_id` | UUIDv4, die das Share-Set identifiziert, zu dem der Share gehört|
| `data`         | Die Bytes des Shares, Base64-kodiert                            |

`data` verwendet das Standard-Base64-Alphabet nach RFC 4648 Abschnitt 4 mit
Padding (`A-Z a-z 0-9 + /` und `=`), das keinen Doppelpunkt enthält. Die
dekodierte Länge MUSS der Länge des Secrets entsprechen.

- `share_set_id` identifiziert ein Share-Set. Shares mit derselben
  `share_set_id` gehören zusammen und werden kombiniert, um das Secret zu
  erhalten.
- `share_id` identifiziert einen einzelnen Share. Damit wird erkannt, dass
  derselbe Share mehrfach geladen wurde.

Die Beziehung zwischen Teilnehmern und Share-Sets wird **nicht** in einer
eigenen Zuordnung gespeichert. Sie wird ausschließlich aus den Share-Dateien
abgeleitet: Ein Teilnehmer gehört zu einem Share-Set, wenn seine Datei
einen Share mit dieser `share_set_id` enthält.

## 4. Wiederherstellungsalgorithmus

Eingabe: eine Menge von Share-Dateien. Ausgabe: das Secret `S`.

1. Alle Dateien gemäß Abschnitt 3 einlesen. Dateien, die sich nicht lesen
   lassen, zurückweisen.
2. Prüfen (siehe Abschnitt 5).
3. Alle Shares aller Dateien nach `share_set_id` gruppieren. Innerhalb einer
   Gruppe Duplikate (gleiche `share_id`) ignorieren.
4. Eine Gruppe ist **vollständig**, wenn sie genau `t` verschiedene Shares
   enthält (verschiedene `share_id`).
5. Eine beliebige vollständige Gruppe wählen und das XOR der dekodierten
   `data` ihrer Shares Byte für Byte berechnen. Das Ergebnis ist `S`.
6. `S`, als Text geschrieben (siehe Abschnitt 6), als Passwort des
   Verschlüsselungswerkzeugs verwenden, um den verschlüsselten Ordner zu
   entschlüsseln. Schlägt das fehl, ein anderes vollständiges Share-Set
   versuchen oder melden, welche Share-Dateien beschädigt sein könnten.

Shares verschiedener Share-Sets DÜRFEN NICHT per XOR verknüpft werden, auch
wenn sie zum selben Secret gehören.

Ist keine Gruppe vollständig, wird gemeldet, dass nicht genügend
Share-Dateien vorliegen.

## 5. Prüfregeln

Vor der Rekonstruktion SOLLTE eine Implementierung prüfen:

- Die erste Zeile jeder Datei ist `format_version`, und die Version ist bekannt.
- Alle Dateien haben dieselbe `secret_id` und denselben `threshold`.
- Keine zwei geladenen Dateien haben dieselbe `share_file_id` (dieselbe
  Datei wurde nicht zweimal geladen).
- Keine `share_id` kommt zweimal mit unterschiedlichem Inhalt vor.
- Keine `share_set_id` kommt innerhalb einer Datei zweimal vor.
- Jedes `data` ist gültiges Base64, und alle Shares haben dieselbe Länge.
- Alle Dateien enthalten gleich viele Shares. Ist `n` bekannt, entspricht
  diese Zahl `C(n-1, t-1)`.

Bei Unstimmigkeiten SOLLTE die Implementierung anhalten und den Konflikt melden,
statt stillschweigend einen der widersprüchlichen Werte zu wählen.

Diese Prüfungen erkennen versehentliche Beschädigungen und Verwechslungen,
keine gezielte Manipulation. Ein manipulierter Share führt zu einem
falschen Secret. Das fällt auf, wenn die Entschlüsselung
des Ordners mit dem rekonstruierten Secret fehlschlägt.

## 6. Verschlüsselter Ordner

Die Werkzeuge dieses Projekts packen und verschlüsseln den Notfallordner
**nicht**. Sie teilen nur das Secret in Shares auf und rekonstruieren das
Secret aus Share-Dateien. Der Notfallordner wird mit einem externen
Verschlüsselungswerkzeug verschlüsselt, wobei das Secret das Passwort ist.
Welches Werkzeug verwendet wird, bleibt dir überlassen. Das Folgende ist ein
Vorschlag, keine Vorgabe.

### 6.1 Vorschlag: 7-Zip

7-Zip (7z-Format) ist frei und quelloffen, sein Format ist öffentlich
dokumentiert, und die Dateien lassen sich auf vielen Systemen mit 7-Zip und
mit anderen Programmen öffnen, die das 7z-Format lesen. Es unterstützt
AES-256-Verschlüsselung.

Beispiel (Optionen bitte gegen deine 7-Zip-Version prüfen):

```
7z a -t7z -mhe=on emergency-folder.7z <Ordner>
```

- `-mhe=on` verschlüsselt auch die Dateinamen im Inneren der Datei.
- Mit `-p` (ohne Passwort) fragt 7-Zip das Passwort interaktiv ab, so dass
  das Secret nicht in der Befehlshistorie oder in der Prozessliste landet.
  Das Secret bei der Abfrage einzugeben oder einzufügen ist besser, als es
  in die Befehlszeile zu schreiben.
- Als Passwort wird das Secret eingegeben.

### 6.2 Das Secret und das Verschlüsselungswerkzeug

Ein Secret kann ein beliebiger Text (zum Beispiel ein Passwort) oder die
Bytes einer beliebigen Datei sein. Ein Text wird als UTF-8-Bytes verwendet.
Bei der Wiederherstellung zeigt `recover.html` das Secret als Text an, sofern
es gültiges UTF-8 ist, und bietet immer an, es als Datei zu speichern
(sinnvoll bei binären Secrets).

7-Zip erwartet wie die meisten Verschlüsselungswerkzeuge ein Passwort als
Text. Für solche Werkzeuge ein Text-Secret verwenden, am besten ein langes
zufälliges Passwort (zum Beispiel aus einem Passwortmanager). Ein binäres
Secret ist nur für Werkzeuge sinnvoll, die eine Schlüsseldatei akzeptieren.

### 6.3 Mehrere Versionen

Es können mehrere Versionen des verschlüsselten Ordners gleichzeitig
existieren: die Kopie auf jedem USB-Stick und aktualisierte Versionen an
anderen Orten. Um einen verschlüsselten Ordner den Share-Dateien
zuzuordnen, wird empfohlen, die ersten 8 Zeichen der `secret_id` in den
Dateinamen aufzunehmen, zum Beispiel `emergency-folder-6d459b0b.7z`.

Ob ein aktualisierter verschlüsselter Ordner mit den vorhandenen
Share-Dateien geöffnet werden kann, hängt vom Secret ab: Wird dasselbe
Secret erneut verwendet, bleiben die vorhandenen Share-Dateien gültig. Wird
ein neues Secret erzeugt, sind neue Share-Dateien erforderlich.

### 6.4 Langfristige Wiederherstellung

Bewahre eine Kopie des Installationsprogramms des Verschlüsselungswerkzeugs
(und einen Vermerk der Version) zusammen mit der Wiederherstellungsseite
auf, damit das Entschlüsseln auch dann möglich ist, wenn das Werkzeug nicht
mehr leicht zu beschaffen ist.

## 7. Referenzimplementierung der Wiederherstellung

Die Datei [recover.py](../recovery_ref/python/recover.py) ist die Referenzimplementierung der
Wiederherstellung. Sie braucht nur Python 3 und dessen Standardbibliothek und
ist kurz genug, um in wenigen Minuten gelesen und geprüft zu werden. Sie
folgt den Abschnitten 3 bis 5 (einschließlich aller Prüfregeln, außer der
Anzahl der Shares pro Datei), gibt das Secret als Text aus oder schreibt es
mit `-o` in eine Datei:

```
python3 recovery_ref/python/recover.py sharefile.1.txt sharefile.3.txt sharefile.4.txt
python3 recovery_ref/python/recover.py -o secret.bin sharefile.1.txt sharefile.3.txt
```

Eine zweite, unabhängige Referenzimplementierung ist
[recover.rs](../recovery_ref/rust/recover.rs). Sie ist in Rust geschrieben, nutzt nur die
Standardbibliothek und besteht aus einer einzigen Datei, daher genügt `rustc`
zum Bauen (ein Cargo-Projekt ist nicht nötig). Sie wendet die Prüfregeln von `recover.py` an (außer der UUID-Formatprüfung)
und gibt das Secret als Text aus (die `secret_id` auf
stderr). Sie hat keine Option `-o`, ein binäres Secret lehnt sie daher mit
einer Meldung ab:

```
rustc -O recovery_ref/rust/recover.rs -o recover
./recover sharefile.1.txt sharefile.3.txt sharefile.4.txt
```

Dieses Repository enthält weitere Implementierungen: [split.html](../split.html)
(Share-Dateien erstellen) und [recover.html](../recover.html) (Secret
rekonstruieren). Jede ist eine einzelne HTML-Datei mit einfachem JavaScript,
die in jedem Webbrowser ohne Netzwerkzugriff läuft. `split.html` bezieht
ihren Zufall aus `crypto.getRandomValues` und testet ihre eigene Ausgabe,
bevor sie den Download anbietet. `recover.html` ist das Standardwerkzeug zur
Wiederherstellung für Teilnehmer. Sie führt die Prüfungen aus Abschnitt 5
durch (außer der Anzahl der Shares pro Datei). Wie `recover.py` und `recover.rs` wurde
sie am durchgerechneten Beispiel aus Abschnitt 2.5 getestet.

## 8. Testvektoren

Das durchgerechnete Beispiel aus Abschnitt 2.5 dient als Testvektor für das
Secret Sharing. Eine Implementierung MUSS aus jedem Paar von Teilnehmern
`A1 B2 C3 D4` rekonstruieren. Die Verschlüsselung des Ordners übernimmt ein
externes Werkzeug und ist nicht Teil dieser Spezifikation, daher gibt es
hier keine Testvektoren dafür.

## 9. Versionierung

Die erste Zeile jeder Share-Datei ist `format_version:<Zahl>` (siehe 3.3).
Die aktuelle Version ist `1`; sie wird von diesem Dokument beschrieben.

- Jede Änderung des Dateiformats erhöht die Versionsnummer.
- Implementierungen MÜSSEN Share-Dateien mit einer unbekannten Version
  zurückweisen, statt zu raten.
- Alte Versionen dieser Spezifikation werden zusammen mit den Daten
  aufbewahrt, damit Share-Dateien einer alten Version auch nach Jahren noch
  gelesen und rekonstruiert werden können.
