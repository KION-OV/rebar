# Flächenbewehrung in KIONOV.rebar

Die lokale Querschnittsrechnung behandelt orthogonal bewehrte Vollplatten und Wände mit vier durchlaufenden Stablagen. Jeder Schnittgrößensatz gehört zu einem Dreieck und genau einer Kombination aus dem Gesamtmodell. Die Endauswahl, die Prüfung der Verlegung und die fachliche Freigabe bleiben bei der Tragwerksplanung.

## Vom Gesamtmodell zur Flächenbewehrung

1. PLAN-Stand, Quellfläche und zugehörigen STRUCT-Bericht wählen. Region, Landesrecht und eingeführte Ausgaben für den Projektzeitpunkt prüfen. Nur die erste Eurocode-Generation ist in diesem Rechenkern abgebildet.
2. Die Flächennormale und beide Bewehrungsrichtungen prüfen. Die Stabachsen bei Platten liegen in den lokalen Richtungen X und Y. Für Wände muss Y vertikal sein. Die Wandseiten entsprechen −Z und +Z. Positive Momente ziehen an −Z.
3. Ortbeton und B500 in Deutschland bewusst auswählen oder die österreichischen Werte einschließlich ihrer Quellen eingeben. Die Eingangsdaten werden an Land, Bundesland und Dicke gebunden. Bei einem Wechsel die nationalen Werte und die Erstrissfälle neu zuordnen.
4. Betonklasse und Stahl, wirksame Zugfestigkeit beim Riss, Kriechzahl, Exposition, Rissgrenze und das erforderliche Nennmaß der Deckung angeben. Die Klassenauswahl setzt fck, fctm und Ecm gemäß Tabelle 3.1. Gesteinskörnung und Festigkeitsentwicklung prüfen.
5. Deckungen, die jeweils äußere Richtung, Durchmesser und Achsabstände aller vier Lagen eintragen. Das Bild zeigt die tatsächliche Höhenlage der Stabachsen. Der Abstand zum freien Rand und zu Öffnungen wird separat eingegeben.
6. Untergrenzen aus gesonderten Nachweisen in mm²/m angeben und begründen. Unter **Erstriss und Zwang** lassen sich weitere Fälle einzeln berechnen. Auch ein Entfall von Zwang braucht eine nachvollziehbare Begründung.
7. Eingaben bestätigen, die gesamte Fläche rechnen und die maßgebenden Kraftsätze aufklappen. Offene Dreiecke und Grenzwertüberschreitungen getrennt prüfen. Für eine geänderte Stabbelegung die Berechnung einschließlich Schub und Gebrauchstauglichkeit wiederholen.

Die eingegebene Teilung ist eine Obergrenze. Nach der Einteilung rechnet das Modul mit dem tatsächlichen Achsabstand jeder Lage. Er verändert den vorhandenen Stahlquerschnitt, die konstruktiven Grenzen und den Rissvergleich. Fehlt bei nur einer Achse ein bestimmbares Raster oder unterschreitet die Verlegung die Mindestfreiheit nach 8.2, bleibt die gesamte Fläche ohne abgeleiteten Bemessungswert. Im Plan bleiben die betroffenen Lagen und der konkrete Grund sichtbar.

## Vorzeichen und Einheiten

| Größe | Bedeutung und Einheit |
|---|---|
| Nx, Ny, Nxy | Normalkräfte und schiebende Membrankraft in kN/m. Zug positiv. |
| Mx, My, Mxy | Biegemomente je Richtung und Drillmoment in kNm/m. Das Drillmoment ist eine Tensorkomponente. |
| Qx, Qy | Querkräfte quer zur Fläche in kN/m entlang der beiden lokalen Schnitte. |
| As | Stahlfläche in mm²/m. Reihenfolge −Z X, −Z Y, +Z X, +Z Y. |
| h, a, d | Bauteildicke, Achsabstand von der eigenen Randfläche und statische Höhe in mm. |

Bei einer manuellen Eingabe sind bereits kombinierte, dem jeweiligen Grenzzustand zugeordnete Kräfte erforderlich. Der Rechenkern multipliziert keine weiteren Einwirkungsbeiwerte. Er hält die acht Werte eines Schnitts zusammen. Doppelte Zuordnungen einer Kombination zum selben Element sowie wechselnde Klassifizierungen werden abgewiesen.

## Tragfähigkeit bei Normalkraft, Schub in der Fläche und Biegung

Für jede STR-Kombination löst der Querschnitt sechs gekoppelte Gleichgewichtsbedingungen. Die Mitteldehnungen und Krümmungen beschreiben den linearen Verlauf von εx, εy und γxy über die Dicke. Die Ingenieurschubdehnung geht mit γxy/2 in den Dehnungstensor ein. Im Gleichgewicht erscheinen Nxy und Mxy ohne zusätzliche Verdoppelung.

Die Betonspannungen werden in den örtlichen Hauptdehnungsrichtungen mit der Parabel-Rechteck-Linie nach 3.1.7 integriert. Es gelten Normalbeton von C12/15 bis C50/60, εc2 = 2 ‰ und εcu2 = 3,5 ‰. Die Querdehnzahl wird für gerissenen Beton zu null gesetzt. Betonzug trägt nichts. Der Ansatz für rein einachsige Beanspruchung verwendet fcd. Für das gerissene mehrachsige Feld wird die Druckfestigkeit über die gesamte Dicke auf 0,6 ν′ fcd begrenzt. Das deutsche Ortbetonprofil setzt dafür den unteren Beiwert für starke Rissbildung an. Dieser bewusst einheitliche Ansatz kann den Flächenbedarf gegenüber einem differenzierten Modell erhöhen.

Jede Stahllage hat ihre eigene Achse und eine elastisch-plastische Kennlinie mit Es = 200 GPa und horizontalem Plateau bei fyd. Die verdrängte Betonfläche wird als schmaler Streifen gleicher Fläche mit demselben Schwerpunkt abgezogen. Druckstahl setzt eine baulich gesicherte Halterung voraus. Für die Druckdehnungsgrenze werden beide Randpunkte und die Drehpunkte nach Bild 6.1 geprüft.

Der Algorithmus trennt die Integrationsbereiche an den Übergängen der Betondrucklinie und an den Stahllagen. Wo sich die Hauptachsen schnell drehen, verfeinert er die Integration am kleinsten Abstand der beiden Hauptdehnungen. Eine gedämpfte Newton-Iteration löst das Gleichgewicht. Die numerische Stützung betrifft nur die Schrittrichtung. Das Restglied wird anschließend am ungestützten Originalquerschnitt und mit feinerer Integration geprüft. Die Momentengleichungen sind für den Vergleich der Restglieder mit 2/h skaliert. Bei fehlender Konvergenz bleibt der Schnitt offen.

Bei Wänden und im österreichischen Profil werden für Druckachsen mit zu kleinen Momenten zusätzlich beide Vorzeichen der Mindestausmitte max(h/30, 20 mm) geprüft. Der originale Schnitt bleibt erhalten. Die Zusatzfälle ersetzen keine Stabilitätsrechnung und keine Prüfung der Imperfektionen im Gesamtmodell.

### Was die vier Bewehrungswerte aussagen

Zunächst wird die vorhandene Belegung nachgerechnet. Falls erforderlich, sucht der Rechenkern schrittweise eine stärkere Belegung im vorhandenen Flächenverhältnis. Er ermittelt danach einen gemeinsamen Satz aus den Stahlkräften, den Mindestwerten und ergänzenden Vorgaben. Jede Reduktionsstufe durchläuft erneut die Gleichgewichts- und Dehnungsprüfung. Ein gesondert berechnetes Minimum jeder einzelnen Lage wäre bei gekoppelten Kraftsätzen ungeeignet.

Die vier ausgegebenen Werte sind eine numerisch verifizierte Bemessungsvariante je Lastsatz an den eingegebenen Achsen. Sie sind kein Optimierungsbeweis. Die Verteilungskarte zeigt je Lage die Hüllwerte über alle zugehörigen STR-Kombinationen. Die Nachrechnung einer realen Verlegung einschließlich ihrer tatsächlichen Achsen ist weiterhin erforderlich. Bei fehlendem STR-Fall oder unbestätigtem Gleichgewicht einer Kombination erhält dieses Element keinen flächigen Bedarfswert. Eine unvollständige Auswertung darf nicht als Nullbewehrung gelesen werden.

### Bewehrungsregeln

- Das deutsche Plattenprofil ermittelt die Biegeuntergrenze aus dem Rissmoment fctm · b · h²/6 bei σs = fyk. Ein elastisches Druckdreieck im gerissenen 1-m-Streifen ergibt den Hebelarm iterativ. Der Hauptstabgrenzabstand wird für beide Richtungen verwendet. Mindestanteil in der schwächeren Richtung und Höchstbewehrung begrenzen die Verteilung.
- Bei Wänden wird je Richtung die Mindestfläche für beide Seiten aufgeteilt. Die deutschen Regeln unterscheiden normale, schlanke und hoch beanspruchte Wände. Die Abstände horizontaler und vertikaler Stäbe, Dicken und die Durchmesserrelation werden kontrolliert. Für querbeanspruchte Wände mit überwiegender Plattenbiegung sind die Regeln für Platten zusätzlich zu beurteilen.
- Die Eingabe prüft die Anordnung der beiden kreuzenden Stäbe jeder Seite, die Deckung, das Größtkorn und den verbleibenden Abstand zwischen beiden Bewehrungspaketen. Der angegebene Nennwert der Deckung ist eine Projektvorgabe. Seine Herleitung aus Dauerhaftigkeit, Verbund und Brand ist gesondert erforderlich.

## Querkraft senkrecht zur Fläche

Für den Vergleich nach 6.2.2 wird die Resultierende √(Qx² + Qy²) der örtlichen Querkräfte verwendet. Der Rechenkern setzt die kleinste statische Höhe und den kleinsten anrechenbaren Bewehrungsgrad aller vier Lagen an. Die kleinsten Größenbeiwerte werden über den Bereich der vier statischen Höhen bestimmt. Nur ein belegter Stabüberstand von mindestens lbd + d erlaubt eine Anrechnung des Längsstahls. Der größte Membranzug vermindert den Widerstand. Günstiger Membrandruck wird nicht angerechnet.

Dieser Vergleich kann ungünstiger ausfallen als eine richtungsbezogene Untersuchung. Eine Überschreitung verlangt eine genauere Richtungsprüfung oder eine Bemessung mit Schubbewehrung. Die Druckstrebenobergrenze, das Versatzmaß, Sonderbereiche und Durchstanzen bleiben eigene Nachweise.

## Gebrauchstauglichkeit

**Spannungen** werden erneut mit den tatsächlich eingegebenen Flächen und gerissenem, linear elastischem Beton gerechnet. Der charakteristische Fall nutzt Ecm. Der quasi-ständige und bei entsprechender Wahl der häufige Fall verwenden Ecm / (1 + φeff). Die effektive Kriechzahl ist für den betrachteten Lastverlauf festzulegen. Ein Überschreiten der Grenze für lineares Kriechen führt zu einem offenen Nachweis. Die Verformung des Gesamttragwerks folgt hieraus noch nicht.

**Erstriss und Zwang** lassen sich je Richtung für zentrischen Zug und einseitigen Biegezug mit begleitender Normalkraft eintragen. Im Erstrissmodell nach 7.3.2(2) gilt As,min = kc · k · fct,eff · Act / σs. Zentrischer Zug belastet beide Lagen dieser Richtung zu gleichen Teilen. Bei einem unter Druck verbleibenden Rand ergeben sich die Zugzonenhöhe aus der linearen Betonspannung und kc aus (7.2). Die Normalkraft ist wie im Schalenmodell bei Zug positiv. Für einen vollständig gezogenen Streifen mit Biegung ist ein gesonderter Ansatz erforderlich. Bei deutschem Profil gibt es eigene Optionen für inneren und äußeren Zwang sowie den Risszeitpunkt.

Für Deutschland berücksichtigt der Ansatz [DIN EN 1992-1-1/NA/A1, 7.3.2(2)](https://www.niedersachsen.de/download/140002/Nds._MBl._Nr._3_2019_vom_24.01.2019_Anlagenband_1-Teil_1.pdf#page=190). Im Regelfall setzt REBAR mindestens 3 MPa an. Für den abweichenden Ansatz mit fctm(t) benötigt es die belegte Festigkeit und den gesicherten Abschluss der Rissbildung innerhalb der ersten 28 Tage. Dazu die Fundstellen in Baubeschreibung, Ausschreibung und Ausführungsunterlagen angeben. Diese Festlegung gilt im Programm nur für das deutsche Profil.

**Rissbreiten** werden im quasi-ständigen Fall und optional bei häufiger oder charakteristischer Beanspruchung nach 7.3.4 verglichen. Ausgangspunkte sind die örtliche Zugspannung des Stahls, der wirksame Betonbereich je Richtung, der maximale Rissabstand und die mittlere Dehnungsdifferenz. Bei weiter Teilung dient (7.14) als oberer Vergleich. Bei mehr als 15° Abweichung der Hauptzugrichtung von der nächstliegenden Achse wird zusätzlich der schräge Rissabstand nach (7.15) ausgewertet. Für diesen ergänzenden Vergleich geht die Hauptzugdehnung am Rand ohne günstige Mitwirkung des Betons ein. Die Hauptzugrichtung stammt aus dem ungerissenen Randspannungszustand. Für dicke Bauteile, unzureichend erfasste Zugzonen und überschrittene Schrägrissvergleiche ist eine vertiefte Beurteilung notwendig.

## Quellen, Reichweite und Kontrolle

- Die [Grundnorm im niedersächsischen Anlagenband 37g](https://www.niedersachsen.de/download/80807/Nds._MBl._Nr._37_2012_vom_30.10.2012_Anlagenband_37g.pdf) enthält die fachlichen Grundlagen in 3.1, 3.2, 6.1, 6.2, 6.5, 7.2, 7.3, 8.2, 9.2, 9.3 und 9.6. Deutsche Parameter sind für die Basis DIN EN 1992-1-1/NA:2013-04 hinterlegt. Die dazugehörigen Änderungsstände und die bauaufsichtliche Einführung sind für das Projekt zu verifizieren. Der vereinfachte Anhang F wird nicht verwendet.
- Für Österreich wird der [nationale Anwendungsstand](https://www.austrian-standards.at/de/shop/onorm-b-1992-1-1-2018-01-01~p2354378) mit Ausgabedatum und Quellen als Eingabe benötigt. Das Rechenmodell bleibt an die erste Generation gebunden. Die [Hinweise von Austrian Standards zum Übergang](https://www.austrian-standards.at/de/standardisierung/standards-verstehen/eurocodes) sind bei der Zuordnung zu beachten. Der österreichische Prüfsatz mit synthetischen Parametern wird ausschließlich für Softwaretests kompiliert.
- Das numerische Schichtenmodell ist eine Implementierungsentscheidung. Die Querschnittsgleichgewichte werden unter den beschriebenen Material- und Dehnungsannahmen gelöst. Eine Validierung gegen anerkannte unabhängige Referenzmodelle, nationale Sonderfälle und projektbezogene Randbedingungen bleibt erforderlich.
- Eine Auswertung für gleichförmig belegte Querschnitte behandelt keine Detailstellen mit Öffnungsrändern, Punktlasten, Auflagerstreifen, Stößen oder abgestuften Bewehrungsfeldern. Ebenso verbleiben Durchstanzen, Brand, Ermüdung, Erdbeben, Bauzustände und globale Stabilität im jeweiligen Fachnachweis.
- Die isolierten Prüfungen umfassen analytischen Zug und Schub, Biegung mit unabhängiger Faserintegration, Vorzeichenwechsel, Überlast, Erstrissfälle, tatsächliche Teilung und unvollständige Kombinationen. Das Modul lässt sich über `cargo test --locked flaechenstahl` prüfen.

Für den vertieften Vergleich der Platte mit Öffnung kann die Umgebungsvariable `KIONOV_SCHALEN_KONTROLLE` auf den lokalen synthetischen Flächenplan im JSON-Format zeigen. `cargo test --locked kritische_schalenfaelle -- --nocapture` liest aus dem ersten Bauteil die Schnittgrößen, die Eingabe und das tatsächlich verlegte Raster. Voraussetzung sind eine Dicke von 240 mm, übereinstimmende Bewehrungs- und Bezugsachsen und ein bestätigter synthetischer Prüfsatz. Ohne Datei werden die kritischen Lastzustände anhand eingebetteter synthetischer Schnittgrößen geprüft.
