# Application 

Hier kommen Notizen rein zur Struktur der App. 
-> Die Datei und Ordner Struktur der Apps auf den verschiedennen Platformen

# macOS

**Die Ordner Struktur:**

File Moth.app/
└── Contents/
    ├── Info.plist
    ├── MacOS/
    │   └── launcher
    │   └── file_moth        ← the binary 
    └── Resources/
        └── AppIcon.icns  

- "File Moth.app" ist ein ausführbarer Ordner
- was passiert wenn die app geklickt wird, wird in Info.plist definiert
- In der Regel wird direkt die executable ausgeführt
- macOS unterdrückt aber alle Terminal Fenster die dadurch aufgerufen werden
- Um das CLI anzuzeigen wird erst ein launcher programm gerufen
- Dieses startet dann file_moth
