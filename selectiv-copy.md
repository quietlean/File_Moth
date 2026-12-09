# Idee selektives Kopieren über nicht lokale Netze

- Problem erstmal nochmal kurz beschreiben:
- Wenn ich einen Ordner ohen weiteres über Tailscale oder magic wormhole schicke kann immer nur ganzer ordner geschickt werden
- es kann nicht wie bei rsync nur der teil geschickt werden der sich geändert hat.
- Mit fällt dafür eine Lösung ein:

**erster Schritt: Karte**
- Es wird von dem origin Ordner und dem ordner am Ziel eine Art Karte geführt auf der alle Datein immer Ordner "eingezeichnet" sind
- (man könnte auch beide Karten auf dem origin geräten speichern. Es wird einfach immer eine Karte vom letzten Safe gespeichert. Dann muss nichts rumgeschickt werden.)
- (-> Nachteil wäre, dass dann nicht berücksichtigt werden kann, dass sich der Ordner am Ziel eventuell geändert hat.)
- Das könnte eine Matrix oder ein Baum oder irgendwas mit Graphstruktur sein 
- Für alle Ordner/Datein ist ein Kürzel und letzteres Änderungsdatum enthalten
- Wenn nun gespeichert werden soll wird die Karte vom ziel zum Origin Gerät geschickt
- Die Karte vom Ziel (der origin im älteren Zustand) wird mit der Karte vom aktuellen Origin verglichen
- Es wird vom ersten Ordner in das Projekt hinein iteriert um zu vergleichen wann die letzte Änderung war
- Nur die Teile der Karten werden verglichen wo Änderungen festgestellt wurden

Prinzip:
                             [Dir.1, Änderung]
                            /                \
              [Dir.2, Änderung]              [Dir.3, Änderung]
              /               \              /               \
              ...

- Wenn hier festgestellt wird, dass Dir.3 in beiden Karten das gleichere Änderungsdatum hat muss dieser komplette Arm nicht weiter untersucht werden
- Wenn sich für Dir.2 die Änderungsdaten unterscheiden, wird weiter in den Arm gegangen, um zu schauen wo die geänderten Datein sind

**zweiter Schritt: rüber schicken und einsortieren**
- Nun müssten alle Datein die sich geändert haben in einen seperaten Ordner kopiert werden
- Es müsste eine List erstellt werden mit allen zu kopierenden Datein: 

Datein = [[Name-Dat, Pfad], [Name-Dat, Pfad], [Name-Dat, Pfad], ...]

- Die Pfade müssten relative Pfade vom Ursprung / dem obersten Parent Ordner sein
- Dann wird der Ordner mit den Datein als tar + die Datei mit der Liste rübergeschickt
- Wenn angekommen wird es entpackt und anhand der Liste werden die Datein an den korrekten Ort kopiert
- Wenn sich in der zwischenzeit etwas am Ordner geändert hat und das kopieren nicht möglich ist:
- -> Ordner werden erschaffen oder es wird abgebrochen und ein fail code an den origin geschickt. Dann kann kompletter Ordner rübergeschickt werden

## wann lohnt sich die Prozedur 
- Die prozedur lohnt sich nur in einem Rahmen:

1. Wenn Ordner eine bestimmte Größe überschreitet. Z.B. 500 MB oder 1GB
2. Wenn der zu kopierende Anteil der des Ordners einen Prozensatz nicht überschreitet. Z.B. 70% 
-> (Prozentsatz hängt aber auch wieder von Ordnergröße ab. Ist der Ordner 3GB oder 500GB.)
-> (auch die Frage: wenn eh sehr viel Kopiert wird, was macht dann noch das erstellen und vergleichen der Karten aus? wenn ordner sehr groß und alles geändert vielleicht viel)

**Ansatz Problem 2**
- Wann der Prozentsatz erreicht ist, bzw. wann quasi der ganze ordner kopiert werden muss ist allerdings aus den Karten nicht zu erfassen
-> Weiteres Maß ist nötig um geänderten Anteil im Vergleich zum letzten Safe zu erfassen
- Es könnte beim Vergleichen der Karten gezählt werden, wie viel Speicher die geänderten Datein bereits einnehmen. Wenn der Speicher z.B. 80% erreicht wird abgebrochen und alles geschickt
-> würde dazu führen, dass Kartenvergleich noch mehr ressourcen verbraucht
- Es könnte auch durch einen konstanten Listener am Origin ordner gezählt werden wie viel Speicher die geänderten Datein einnehmen. 
- gleichzeitig könnte die Karte erneuert werden 
-> Am zeitpunkt vom nächsten Safe wäre dann der Wert von zu kopierendem Speicher + die neue aktualisiert Karte bereits fertig

**Prozentsatz**
- rozentsatz bei dem kompletter Ordner kopiert wird
- ob das überhaupt nötig ist müsste noch untersucht werden


P = 0,7 bis 10 GB (Beispiel)
+ 1 GB -> P = P + 0,01 

+ 200 GB -> P = 0,9 
Man könnte bei 0,9 oder 0,95 Obergrenze machen 

## Rust umsetzung 

Crates um Ordner abzulaufen:
- walkdir: wohl standard für rekursives Ablaufen von Ordnern
- jwalk: ist wohl schneller bei großen ordnern
- notify: nach Änderungen ausschau halten und map aktualisieren

Crates für Hashmap: 
- Papaya: https://docs.rs/papaya/latest/papaya/ 
- HashMap: Rusts standard HashMap crate glaube > https://doc.rust-lang.org/std/collections/struct.HashMap.html
- sollte gegen HashDos Attacken stabil sein

# Serialisierung

- Die HashMaps müssen in einer Dattei gespeichert werden
- Diese Datei sollte möglichst schnell lesbar sein
- Serde kann HashMaps in verschiedene Formate serialisieren
- Ich denke über zwei Optionen nach:

**RMP**

https://crates.io/crates/rmp-serde 

- RMP = Rust Message Pack
- Ist ein binäres Format das platformübergreifend funktioniert

**Bincode 2.x**

https://docs.rs/rs-bincode/latest/bincode/

- In dieses Format kann am schnellsten Serialisiert werden
- wichtig zu beachten: Bincode 2
- Bincode zwei kann man so einstellen das die Datein auch platformübergreifend gelesen werden können

# Optionen

Optionen die man für die User erstellen könnte: 
- skip hidden files
