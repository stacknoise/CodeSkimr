# Third-party software

CodeSkimr is built on free libraries. Their licences ask that the licence text travels with the program; the tab "Third-party" of the settings shows these texts, so you always find them in the program you run.

## Third-party software

The tab lists every licence text once, together with the libraries and their versions that it covers.

### How to open

Open **Settings** and choose the tab **Third-party** between "Info" and "Diagnosis".

### Layout

At the top are the title, the number of libraries and licence texts, and the button **Save as file**. Below it a short note and the search field. Then one card per licence text: the licence and the line with the holder, the number of libraries, the button **Show text** and the names of the libraries with their versions.

![The tab “Third-party” with one card per licence text](../../screenshots/third-party/ui-list-petrol.png)

![A card with the licence text opened](../../screenshots/third-party/ui-text-petrol.png)

### Controls

- **Show text** opens the full licence text of the card; **Hide text** folds it again.
- The search field narrows the cards by the name of a library, by the licence or by the holder.
- **Save as file** downloads all texts, each once under the libraries it covers, as the plain file `THIRD-PARTY-NOTICES.txt`.

### What you can read

| Question                                | Answer                                                                                       |
| --------------------------------------- | -------------------------------------------------------------------------------------------- |
| Which libraries are in the program?     | The names under each card, with the version that is built in.                                |
| Under which licence do I get a library? | The label at the left of the card, for example "MIT" or "Apache-2.0".                        |
| Who holds the copyright?                | The line in bold in the card, and the full text under **Show text**.                         |
| Why does a text say "Standard text"?    | The library has no licence file of its own; the card shows the standard text of its licence. |

### Example

You are asked which licence the library `axum` is under. You type "axum" into the search field, see that it is under MIT together with two other libraries, open **Show text** and read the holder.

### Limits

- The list covers what is built into the program and its pages. The language tools that you install yourself for level 2 (for example `scip-go`) are not part of CodeSkimr and are not listed.
- The list is made when the program is built; it names the versions of that build.
