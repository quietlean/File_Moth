# File Moth

Eyo Wassup 

## Lil Project Structure Explanation 🪼

This Rust project is using a cargo workspace structure. That means it's one cargo project that contains the source code for multiple binaries, aka multiple packages. File Moth uses all these packages at on point or another. The packages sit in the _crates_ folder. The project contains the following packages:

- **file_moth** = The main package of File Moth. It contains most of the code and is used to create the applications main binarie.
- **file_pick** = Contains the code for a little utilitie app which is used to call the file picker. 
- **(soon) moth_launcher** = Contains the code for the binarie which calls file_moth in the app bundle version of File Moth.

To build the debug version of all binaries run: 
```
cargo build
``` 
To run the debug version of File Moth run: 
```
cargo run -p file_moth
```
You can find more information on cargo workspaces [here](https://doc.rust-lang.org/cargo/reference/workspaces.html).


![File Moth Logo](/ornamentation/Moth-3.png)
