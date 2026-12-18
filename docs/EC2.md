# Querschnittsrechnung am Träger

## Arbeitsablauf

1. Einen geraden Rechteckträger anlegen, Deckungen und Bügel eingeben. Im Bereich **Längsbewehrung** Stäbe, Abschnitte und Verankerungen zuordnen. In den Endbereichen zwischen einem Stabende und dem nachgewiesenen Beginn seiner Wirksamkeit rechnet REBAR diesen Stab nicht an.
2. Im **Planblatt** DE oder AT, Bundesland, Beton, Exposition und Regelwerk mit Ausgabe eintragen. Im Arbeitsbereich **EC2** Generation, EC2-Ausgaben und Parameterquellen mit Abschnitten und Stand dokumentieren. Die Eingaben sind je Träger und Land getrennt. Nur für die erste Generation ist ein Rechenmodell hinterlegt. Bei Änderung der Zuordnung, des Rechenlaufs oder der Planbasis die Angaben erneut abgleichen. Veraltete Kombinationen über **STRUCT-Fallwahl zurücksetzen** lösen.
3. Aus dem STRUCT-Bericht alle benötigten Kombinationen mit **Alle Stationen** einschließen. Alternativ unter **Manuelle Einwirkung** Name, Art, Station ab A in mm, Seite, alle sechs bereits gewichteten Größen und die Herkunft eingeben. Null explizit eintragen. Die lokale Vorzeichenkonvention ist die von STRUCT am linken Stabteil. N positiv bedeutet Zug, positives My zieht oben. Bei einer Einzellast beide Seiten separat eingeben.
4. Material, Nachweisgrenzen und den Bezug des Druckgurts ergänzen. Alle Spannungen in MPa, Längen in mm, Flächen in mm² und Beiwerte dimensionslos. Der Bereich **Prüfprotokoll** wertet die Vorschau aus. Die Planausgabe verwendet die übernommene Verteilung. Ein Fehler sperrt diese Ausgabe. Über das gesonderte Prüfprotokoll lassen sich auch Abweichungen zur Bearbeitung ausgeben. Änderungen sind lokal rücknehmbar. Entwurf sichern und zusammen mit dem zugehörigen PLAN-Stand wieder öffnen.

## Zuordnung und Rechengang

`designBasis` nach `kionov.design-basis/1` wird mit dem Rechenlauf gespeichert. Der Import kontrolliert eindeutige Kombinationen, Basisfälle, Leiteinwirkung und bei linearer Rechnung die Superposition der Elementendkräfte. Die bereits gewichteten Schnittgrößen werden direkt ausgewertet. ULS_STR dient der Tragfähigkeit, SLS_CHAR der Spannungsbegrenzung, SLS_FREQ und SLS_QP dem Rissvergleich, SLS_QP zusätzlich der quasi-ständigen Betondruckspannung. EQU, GEO, FAT, ACC und SEIS bleiben gesonderte Aufgaben. Bei Altberichten mit Stationen ist eine explizite Einstufung mit Herkunft möglich. Berichte ohne Stationen erfordern manuelle Einwirkungssätze.

Für jeden Vergleich wird die größte Ausnutzung der **auswertbaren** Stationen mit vollständigem gleichzeitigem Kraftvektor ausgegeben. Offene Stationen sind separat aufgeführt. Die Extrema der Einwirkungen schließen auch Randstationen ein. Am Lastsprung gilt links die vorangehende Bügelteilung und rechts die folgende. Das Programm rekonstruiert keine Zwischenextrema.

### Biegung und Normalkraft

Für den konstanten Vollrechteckquerschnitt aus Normalbeton C12/15 bis C50/60 gilt ein ebener Dehnungsverlauf. Im Grenzzustand der Tragfähigkeit integriert REBAR das Parabel-Rechteck-Diagramm mit 2 und 3,5 ‰ für Beton und elastisch bis fyd mit horizontalem Fließast für Stahl. Der verdrängte Beton wird an jedem Stab abgezogen. Zweipunkt-Gaußintegration in den nach Spannungsast getrennten Teilflächen integriert die Kraft und ihr statisches Moment. Die Dehnungsgrenze des Stahls ist Projekteingabe. Eine Intervallsuche löst das Normalkraftgleichgewicht für beide Krümmungsrichtungen. Das ausgewiesene Momentenverhältnis bezieht sich auf den jeweiligen N-Schnitt der Tragkurve.

Bei der Bedarfssuche werden die wirksamen Stahlflächen an ihren vorhandenen Orten gemeinsam skaliert. Das Ergebnis gilt für dieses Lagenverhältnis. Es optimiert weder Stabdurchmesser noch Druckbewehrung. Bei DE wird der eingegebene Mindestwert zusätzlich mit dem Rechteck-Rissmoment aus fctm geteilt durch fyk und den vorgegebenen Hebelarm verglichen. Als Obergrenze gilt der kleinere Wert aus Projektvorgabe und 8 % der Betonfläche, mit allen im Schnitt vorhandenen Stäben einschließlich Stößen. Für AT sind Mindest- und Höchstwerte zu belegen.

### Schub und Torsion

Für lotrechte zweischenklige Bügel vergleicht REBAR VEd/(z fyd cot θ) mit dem Mindestwert ρw,min b und der vorhandenen Fläche je Teilung. Die Druckstrebengrenze ist αcw b z ν1 fcd/(cot θ + tan θ). Die deutsche Variante begrenzt z und cot θ für das vereinfachte Verfahren. Der Druckgurt und die Verankerung sind gesondert zu prüfen. Die Zusatzlängskraft 0,5 |VEd| cot θ wird als Stahlreserve am Zuggurt berücksichtigt. Dieser konservative Vergleich ersetzt keine verschobene Zugkraftlinie oder Auflagerbemessung.

Für Torsion ist ein geschlossener Bügel mit vier symmetrischen Eckstäben am Ersatzhohlkasten erforderlich. Aus Ak = (b − tef)(h − tef) und dem zugehörigen Umfang uk folgen je Schenkel TEd/(2 Ak fyd cot θ) und längs TEd uk cot θ/(2 Ak fyd). Der Längsanteil wird auf alle vier Ecken verteilt und vor dem zweiten N-My-Vergleich reserviert. Die Druckstreben werden linear mit VEd/VRd,max + TEd/TRd,max verglichen. DE verwendet hier 45°. Die günstigere quadratische Interaktion wird nicht genutzt. Die konstruktive Eignung des Schlusses ist gesondert zu prüfen.

### Gebrauchstauglichkeit

Zustand II wird mit linear-elastischem Stahl und Beton ohne Betonzug im N-M-Gleichgewicht gerechnet. Die Rissbreite folgt aus maximalem Rissabstand und mittlerer Dehnungsdifferenz nach 7.3.4 für abgeschlossenes Rissbild und eine gleichmäßige Zuglage. Eingaben sind unter anderem fct,eff, kt, die Produkte der Rissbeiwerte, Abstandslimit, As,min aus Zwang und wmax. Der optionale günstigere deutsche Deckel für den Rissabstand wird nicht genutzt. Die Spannungs- und Rissgrenzen sind für die gewählte Kombination fachlich zu bestimmen. Das hier verwendete elastische Modell berechnet keine vollständige Lastgeschichte.

Für die Verformung sind je Feld und quasi-ständiger Kombination wI und wII aus einer gesonderten Systemrechnung samt Kriechen und Schwinden, Rissmoment, Momentenbetrag, β und Grenzwert anzugeben. Oberhalb des Rissmoments interpoliert REBAR mit ζ = 1 − β (Mcr/M)². Unterhalb gilt wI. Die Näherung setzt die Anwendbarkeit des Momentenverhältnisses für die betrachtete Biegung voraus.

## Geltung und Quellen

Grundlage sind [EN 1992-1-1 in der deutschen Fassung 2011](https://www.niedersachsen.de/download/80807/Nds._MBl._Nr._37_2012_vom_30.10.2012_Anlagenband_37g.pdf), Abschnitte 3.1, 3.2, 6.1–6.3, 7.2–7.4 und 9.2, und für DE der [deutsche Nationale Anhang](https://www.niedersachsen.de/download/140002/Nds._MBl._Nr._3_2019_vom_24.01.2019_Anlagenband_1-Teil_1.pdf), insbesondere 6.2.3, 6.3.2, 7.3.4 und 9.2.1.1. Der lokale Anhang vom April 2013 wurde gezielt abgeglichen. Der [Katalog zur ÖNORM B 1992-1-1:2018](https://www.austrian-standards.at/de/shop/onorm-b-1992-1-1-2018-01-01~p2354378) belegt Titel und Ausgabe. Die österreichischen nationalen Parameter müssen aus der gültigen Projektgrundlage eingetragen werden. Die Anwendung bestätigt keine bauaufsichtliche Geltung.

Zweiachsige Biegung, Vy, unsymmetrische Lagen quer zur Biegeebene, Vorspannung, Sonderquerschnitte, lokale Öffnungsbereiche, D-Bereiche, Ermüdung, Brand und Erdbeben sind mit diesem Modell nicht abschließend nachweisbar. Die Anwendung gibt keine Freigabe.

## Fachabgleich

Der analytische Referenzfall verwendet eine Druckzone von 100 mm mit resultierender Kraft 300 × 100 × 20 × 17/21 N und Schwerpunkt 100 × 99/238 mm ab Druckrand. Ein zweiter Vergleich verwendet eine dreieckige Druckzone im Zustand II. Der optionale Test `cargo test --locked bemessung_austausch -- --ignored` erwartet unter REBAR_ABGLEICH den bisherigen synthetischen Entwurf und die STRUCT-Dateien in Bemessung/DE und Bemessung/AT. Nur dort werden die ausdrücklich synthetischen Eingaben verwendet. Bestehende Dateien werden nicht überschrieben.
