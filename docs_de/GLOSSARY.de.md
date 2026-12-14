# Glossar

Diese Begriffe gelten in allen Dokumenten dieses Projekts. Jeder Begriff
hat genau eine Bedeutung. Im Zweifel den Begriff genau so verwenden, wie er
hier steht. Englische Version: [GLOSSARY.md](../GLOSSARY.md).

## Kernbegriffe

| Begriff | Bedeutung | Feld in der Share-Datei |
|---|---|---|
| **Teilnehmer** | Eine Person, die einen USB-Stick mit einer Share-Datei erhält. (Gemeint sind alle Geschlechter.) | (keines) |
| **Secret** | Der Wert, der auf die Teilnehmer aufgeteilt wird: ein Text (zum Beispiel ein Passwort) oder die Bytes einer beliebigen Datei. Er dient als Passwort des Verschlüsselungswerkzeugs. | `secret_id` |
| **Share-Set** | Eine Menge von genau `t` Shares, deren XOR das Secret ergibt. Für jede Kombination von `t` Teilnehmern gibt es ein Share-Set. | `share_set_id` |
| **Share** | Ein einzelner Wert, so lang wie das Secret. Jeder Share gehört zu genau einem Share-Set. Ein Share ist eine Zeile einer Share-Datei. | `share_id` |
| **Share-Datei** | Die Datei eines Teilnehmers. Sie enthält alle Shares dieses Teilnehmers. | `share_file_id` |

So hängt es zusammen: Das Secret wird in Share-Sets aufgeteilt. Jedes
Share-Set besteht aus `t` Shares. Jeder Share geht an einen Teilnehmer, und
jeder Teilnehmer erhält alle seine Shares in einer Share-Datei.

Bei `n` Teilnehmern und Schwellenwert `t` gibt es `C(n, t)` Share-Sets, und
jeder Teilnehmer besitzt `C(n-1, t-1)` Shares.

## Verwandte Begriffe

| Begriff | Bedeutung |
|---|---|
| **Notfallordner** | Die gesammelten Informationen (Dokumente, Notizen) vor der Verschlüsselung. |
| **verschlüsselter Ordner** | Die einzelne Datei, die den Notfallordner enthält, mit dem Secret von einem Verschlüsselungswerkzeug verschlüsselt. Beispiel: `emergency-folder.7z`. |
| **Verschlüsselungswerkzeug** | Das externe Programm, das den Notfallordner verschlüsselt und entschlüsselt. Empfohlen wird 7-Zip, es ist aber nicht vorgeschrieben. |
| **Aufteilungsseite** | Die Datei `split.html`. Sie öffnet sich in einem Webbrowser, funktioniert offline und teilt das Secret in Share-Dateien auf. Sie wird von der Person benutzt, die den Notfallordner anlegt. |
| **Wiederherstellungsseite** | Die Datei `recover.html`. Sie öffnet sich in einem Webbrowser, funktioniert offline und rekonstruiert das Secret aus Share-Dateien. Das ist der Standardweg für Teilnehmer. |
| **Schwellenwert `t`** | Die Anzahl der Teilnehmer, die zur Rekonstruktion des Secrets nötig ist. |
| **`n`** | Die Gesamtzahl der Teilnehmer. |
| **USB-Stick** | Das Medium, auf dem ein Teilnehmer seine Share-Datei und Dokumente erhält. |

## Verben

| Verb               | Bedeutung                                                                          |
|--------------------|------------------------------------------------------------------------------------|
| **aufteilen**      | Das Secret in Share-Sets und Shares zerlegen (beim Erstellen, Aufteilungsseite).   |
| **rekonstruieren** | Das Secret aus Share-Dateien gewinnen (Wiederherstellungsseite).                |
| **entschlüsseln**  | Den verschlüsselten Ordner mit dem Secret öffnen (Verschlüsselungswerkzeug).       |
| **wiederherstellen** | Der gesamte Ablauf: Secret rekonstruieren, dann den verschlüsselten Ordner entschlüsseln. |

## Regeln

1. „Share“ bedeutet immer nur den einzelnen Wert. Nie die Datei, und nie
   das, was ein Teilnehmer „besitzt“. Ein Teilnehmer besitzt eine
   Share-Datei.
2. Eine Share-Datei gehört zu einem Teilnehmer, identifiziert ihn aber
   nicht. Sie enthält keine Namen.
3. Dokumente für Laien verwenden dieselben Begriffe. Beim ersten Vorkommen
   steht die Erklärung in Klammern, zum Beispiel „Share-Datei (die Datei
   mit deinem Teil des Secrets)“.
4. Die Meldungen der Aufteilungsseite und der Wiederherstellungsseite verwenden dieselben Begriffe, zum Beispiel
   „Not enough share files“.
