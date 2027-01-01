<img src="assets/rustygroups-256.png" width="96" alt="">

# RustyGroups

O zonă cu nume pe desktop, care grupează scurtături și fișiere. Este gândită ca addon pentru
[rustyfiles](https://github.com/gelenmedya/rustyfiles): un program separat, care stă imediat deasupra desktopului desenat de
rustyfiles (sau de Explorer) și sub toate celelalte ferestre, inclusiv după Win+D.

[English](README.md)

## Folosire

Clic dreapta pe **titlul** unei zone deschide comenzile ei și **Setări**. Clic dreapta pe o **iconiță** deschide meniul rustyfiles sau
Windows pentru ea.

- **Mutare:** trage de titlu. Aproape de bara de activități, de marginea ecranului sau de altă zonă, zona se lipește; tragi mai departe și
  se dezlipește. De ce anume se lipește alegi din Setări › Lipește de. **Redimensionare:** trage de margini. **Blochează zona** le oprește
  pe amândouă.
- **Adăugare:** trage iconițe de pe desktop în zonă. Fișierele **rămân în folderul Desktop**; zona doar le ascunde de pe desktop
  (atributele „ascuns” și „sistem”), ca să nu apară de două ori.
- **Acest PC, Coșul de reciclare și scurtăturile tuturor utilizatorilor:** Adaugă de pe desktop. (rustyfiles nu le lasă trase în afara
  desktopului.) Cele de sistem se ascund prin setarea Windows „Desktop icon settings”; cele din `C:\Users\Public\Desktop` cer o dată
  acordul administratorului, care dă contului tău doar dreptul de a le schimba atributele. Setări › Iconițe de desktop le arată în zonă
  fără să schimbe desktopul.
- **Ordine:** trage iconița în alt loc din zonă; o linie albastră arată unde ajunge. Setări › Vizualizare › Așezare liberă lasă iconițele
  în orice loc. O zonă care arată un folder are Setări › Sortează după.
- **Scoatere:** trage iconița înapoi pe desktop.
- **Vizualizare:** iconițe, listă sau detalii pe coloane, din Setări › Vizualizare.
- **Miniaturi:** pozele și celelalte fișiere pentru care Windows are o miniatură o arată; la început apare iconița. Fișierele aflate doar
  în cloud rămân cu iconița, ca să nu se descarce nimic, la fel folderele, scurtăturile și programele.
- **Deschidere:** dublu clic. Folderele se deschid în rustyfiles.
- **Taste**, pentru zona în care ai dat clic: Ctrl+A, Ctrl+C, Ctrl+X, Ctrl+V și F2 pentru redenumire.
  **Delete trimite chiar fișierul în Coșul de reciclare**, nu îl scoate doar din zonă; o iconiță de sistem doar iese din zonă.
- **Mai multe zone:** Zonă nouă, din meniul unui titlu sau al desktopului Windows (pe Windows 11, la Afișează mai multe opțiuni). O
  iconiță se trage direct dintr-o zonă în alta. Șterge zona readuce fișierele ei pe desktop; ultima zonă nu se poate șterge.
- **Strângere la titlu:** dublu clic pe titlu. Zona strânsă se deschide cât timp mouse-ul e pe ea. Titlul poate sta sus sau jos, iar zona
  se poate strânge în sus sau în jos.
- **Ascundere:** Ascunde până trece mouse-ul. Rămâne doar un contur slab. Dacă ai uitat unde e, pornește programul încă o dată: apare
  câteva secunde.
- **În față:** Setări › Scurtătură pentru zone în față; oprită până alegi una. Arată toate zonele, deschise, peste programe. Aceleași
  taste, Esc, un clic în altă parte sau deschiderea unui fișier le trimit înapoi.
- **Mai transparentă cât e strânsă:** Setări › Opacitatea cât e strânsă, pentru titlu, text și chenar; deschisă, zona arată ca înainte.
- **Viteză:** Setări › Animații și așteptare alege cât de repede se mișcă zonele și cât așteaptă până se deschid și se închid, pentru
  toate zonele odată.
- **Arată un folder…:** zona afișează un folder; ce tragi atunci în ea se **mută** în acel folder (cu Ctrl se copiază), iar ce tragi din
  ea pe desktop se mută acolo.
- **Pornire automată:** Pornește odată cu Windows. Oprită de la început; la dezinstalare se șterge singură.
- **Aspectul:** zonele urmează rustyfiles din mers: tema și culorile, accentul, materialul ferestrelor (Mica, Mica Alt, Acrylic, Solid,
  HyperGlass), fontul și mărimea textului. Fără fișierul de aspect al rustyfiles urmează tema și accentul din Windows. Opacitatea fiecărei
  zone rămâne a ta. O zonă poate avea culorile ei (Setări › Teme), colțurile, mărimea iconițelor și a textului ei; „Ca în RustyFiles” îi
  dă înapoi culorile obișnuite.
- **Aranjări:** salvează o copie a tuturor zonelor și o restaurează, sau importă zonele din Portals, ale cărui fișiere sunt doar citite.
- **Limba:** Automat înseamnă limba din rustyfiles, apoi cea din Windows. Sunt incluse româna, engleza, germana, coreeana și chineza
  simplificată; o altă limbă se poate adăuga cu un fișier (vezi [README.md](README.md#language-packs)).

La închidere (și la închiderea Windows) iconițele redevin vizibile pe desktop. Dacă programul a fost oprit forțat,
`rustygroups.exe --quit` sau următoarea pornire le readuce sub control.

Iconițele grupate rămân ascunse și cu „afișează fișierele ascunse” pornit; apar estompate pe desktop doar dacă se afișează și fișierele
de sistem protejate. O scurtătură a tuturor
utilizatorilor nu se vede pe desktop la niciunul dintre ei cât timp este într-o zonă.

Setările sunt în `%APPDATA%\rustygroups\config.json`, culorile salvate în `themes.json`, iar copiile zonelor în `Backups`, alături.

Cu HyperGlass, zonele îndoaie imaginea vie a ecranului, ca ferestrele rustyfiles. Imaginea e doar desenată, nu se păstrează și nu se
trimite nicăieri. Înainte de Windows 11 24H2, zonele cu sticlă pot lipsi din capturile de ecran.
