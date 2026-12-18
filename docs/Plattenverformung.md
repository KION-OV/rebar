# Plattenverformung im Gebrauchszustand

REBAR integriert die Krümmung eines horizontalen Plattenstreifens längs einer frei gewählten Achse. Die Eingabe gehört zum Fachstand der Fläche. Grundlage sind die verlegten, zugeschnittenen Stäbe und die zusammengehörigen Schnittgrößen jeder Gebrauchskombination. Die Rechnung liefert eine lokale Biegelinie. Die globale Durchbiegung einer zweiachsig tragenden Platte erfordert ein entsprechendes Tragmodell.

## Ablauf

1. Im Flächeneditor Geometrie, Material und Verlegung einschließlich der Öffnungen prüfen. Die lokale +Z-Achse muss nach oben zeigen. Unter „Verformung“ die Streifenrechnung aktivieren.
2. Die vollständige quasi-ständige Kombination vor dem Ausbau wählen. Sie beschreibt den Zustand ab der Erstbelastung. Eine tatsächlich früher aufgetretene Lastspitze kann über einen separaten charakteristischen Satz der Rissprüfung zugeordnet werden. Die anderen quasi-ständigen Kombinationen werden jeweils als eigene Endzustände berechnet.
3. Klima, Zementklasse, Trocknungsbeginn, Alter bei Erstbelastung, Ausbau und Endzeitpunkt angeben. Für den Endzeitpunkt ist auch der Grenzwert bei unendlicher Dauer möglich. Abweichungen zur effektiven Kriechzahl der Flächenbemessung begründen.
4. A und B im Grundriss verschieben oder als lokale Bewehrungskoordinaten in Millimetern eingeben. Die Breite wird symmetrisch zur Achse abgetragen. Für Felder entsprechen die Endpunkte den maßgebenden Auflagerachsen. Beim Kragarm ist A die Einspannung und B das freie Ende. Die Stützweite und Randbedingungen müssen zum zugrunde liegenden Tragmodell passen.
5. Überhöhung, Bewegungen der Auflager, Projektgrenzen und die Grundlage der Streifenwirkung angeben. Bei Bedarf die Biegeschlankheit vergleichen. Maßgebende Auflager, Ausbauelemente und Bauzustände erfordern einen projektbezogenen Beleg.
6. Den Flächenstand bestätigen und berechnen. Änderungen der Geometrie, der Bewehrung, der Verlegerichtung, der Lasten oder der Streifeneingaben verändern den Prüfstand. Eine Variante wird mit ihrer tatsächlichen Neuverlegung ausgewertet. Das Übernehmen einer Variante macht die bisherige Bestätigung ungültig.

## Geometrie und Schnittgrößen

Alle Längen im Streifenmodell sind in mm angegeben. Die Schalenwerte enthalten Nx, Ny und Nxy in kN/m, Mx, My und Mxy in kNm/m sowie Qx und Qy in kN/m. Zug ist positiv. Ein positives Moment zieht an der Unterseite. Die lokale Richtung des Streifens läuft von A nach B, die Querachse liegt links davon.

Der Bezug zum PLAN- und STRUCT-Stand wird von der Flächenbemessung geprüft. Netz, Kontur und Stäbe werden in das gemeinsame Bewehrungssystem gebracht. Anschließend werden die beiden Tensoren und der Querkraftvektor in die Streifenachsen gedreht. Je Kombination ist ein vollständiger, eindeutiger Datensatz für jedes Dreieck erforderlich. Die über die Breite gemittelten Einwirkungen werden innerhalb genau einer Kombination gebildet. Unabhängige Maxima verschiedener Lastfälle werden nicht miteinander kombiniert.

An Kontur-, Dreiecks- und Stabgrenzen entstehen eigene Integrationsabschnitte. Der Algorithmus berücksichtigt auch die Schnittpunkte der Kanten mit den beiden Streifenrändern. Die Beiträge der Dreiecke ändern sich innerhalb eines solchen Abschnitts linear mit der Station. Lücken, Überlagerungen und angeschnittene Öffnungen unterbrechen die Auswertung über die gesamte Spannweite. Der Bericht weist die betroffenen Stationen und die verfügbare Breite aus. Es gibt keine Überbrückung der Öffnung durch eine geringere Ersatzbreite. Neben der Öffnung angelegte, durchgehende Streifen bleiben auswertbar.

Für manuelle Flächenwerte muss entweder eine konstante Wirkung belegt oder jede GZG-Kombination über ein eigenes vollständiges Stationsprofil beschrieben werden. Die lokalen Werte der Stationen liegen in den Bewehrungsachsen vor. Zwischen den Stationen wird linear interpoliert. Die Profile beginnen bei A und enden bei B. Die Zuordnung zu den Grenzzuständen und die Flächenbemessung der manuellen Eingabe bleiben separat zu prüfen. STRUCT-Sätze lassen sich durch manuelle Profile nicht überschreiben.

## Querschnitt und Rissbildung

Für jede Station zählen die zugehörigen Stabachsen der vier Bewehrungslagen innerhalb der gewählten Breite. Ein Stab genau auf der Streifengrenze trägt die Hälfte bei. Die Achshöhen folgen der tatsächlichen Lage und Reihenfolge der Netze. Abgeschnittene oder fehlende Stäbe werden nicht über ihr Ende hinausgeführt. Die Rechnung setzt wirksamen Verbund voraus. Verankerung und Übergreifungen sind gesondert nachzuweisen. Randzulagen, Bügel und sonstige Zulagen erhalten keine pauschale Gutschrift.

Je Meter Plattenbreite werden Schwerpunkt und Trägheitsmoment des ideellen Querschnitts bestimmt. Im Zustand I wirkt der gesamte Beton mit. Im Zustand II wird die Lage der Druckzone für das gleichzeitig wirkende Paar aus Längskraft und Biegemoment bis zum Gleichgewicht iteriert. Der vom Stahl verdrängte Beton wird nur in der jeweils wirksamen Betonfläche abgezogen. Können die tatsächlich verbleibenden Stäbe nach dem Aufreißen kein stabiles Gleichgewicht bilden, wird die betreffende Kurve ausgesetzt.

Die Interpolation der Krümmungen folgt 7.4.3 mit β = 1 für den Kurzzeitvergleich und β = 0,5 für die anhaltende Beanspruchung. Im ungerissenen Zustand ist ζ null. Bei proportionaler Steigerung des gesamten N-M-Paares bestimmt das Erreichen der Zugfestigkeit den Skalierungsfaktor der Erstrisslast. Für reine Biegung ist dies Mcr/M. Bei der Erstbelastung wird der kleinere Wert aus der altersabhängigen Zugfestigkeit und der wirksamen Zugfestigkeit der Fläche verwendet.

In der Modellierung der Lastgeschichte bleibt die stärkste bereits berechnete Rissbildung derselben Zugseite erhalten. Der Bericht trennt den aktuellen Verteilungsbeiwert, den früheren Wert und den tatsächlich angesetzten Wert. Diese Annahme ist eine zusätzliche Modellentscheidung. Sie ist keine allgemeine Regel zur Rissschließung. Entlastung, Lastumkehr oder ein überwiegend axialer Spannungszustand werden gesondert ausgewiesen. Die eigentliche Rissbreitenprüfung bleibt Bestandteil der Flächenbemessung.

## Zeitabhängigkeit

Der Zeitverlauf nach 3.1.4 und Anhang B setzt einen Normalbeton bis C50/60, konstante mittlere Luftfeuchte und eine mittlere Temperatur bis zur Erstbelastung voraus. Für die spätere Erhärtung werden 20 °C angesetzt. Die Temperatur- und Zementkorrektur beeinflusst das Belastungsalter für den Kriechbeiwert. Für die Dauer des Lastintervalls zählen die tatsächlichen Tage. Bei niedrigem Reifegrad und sehr früher Belastung ist eine gesonderte Festigkeitsentwicklung erforderlich.

Die wirksame Dicke h0 = 2 Ac / u ergibt sich für die großflächige Platte aus der Anzahl trocknender Oberflächen. Bei abweichendem Umfang kann h0 direkt vorgegeben werden. Die Trocknungsschwinddehnung und das autogene Schwinden werden für den Ausbau und den Endzeitpunkt separat ermittelt. Die freie Verkürzung ist als positiver Betrag angegeben. Der Benutzer kann die drei Kriechzahlen und beide Schwindmaße mit einem projektspezifischen Nachweis ersetzen. Die Zeitwerte nach Anhang B bleiben zum Vergleich erhalten.

### Zwei Zeitstufen

Die erste Belastung P0 wirkt ab t0. Die Differenz zur jeweiligen Endkombination P1 wirkt ab dem Ausbauzeitpunkt ta. Die Schnittgrößen beider Zustände werden auf derselben Achse und am selben Ort ausgewertet. Für die wirksamen Moduln gilt Ec,eff = Ecm / (1 + φ) nach 7.20. Der bereits in der Flächenbemessung angesetzte Wert φeff wird zum Abgleich angezeigt und nicht erneut eingerechnet.

Sei K(P,E) die interpolierte mechanische Krümmung eines Querschnitts. Dann ergeben sich die beiden mechanischen Anteile aus

- K(P0, E(ta,t0)) beim Ausbau,
- K(P0, E(t,t0)) + K(P1, E(t,ta)) − K(P0, E(t,ta)) am Ende.

Dadurch wird nur die Änderung der Beanspruchung mit der kürzeren Kriechdauer belastet. Die Differenzbildung ist für den ungerissenen linearen Zustand unmittelbar nachvollziehbar. Bei einem Wechsel des Risszustands ist sie eine Näherung für die Lastgeschichte. Ein Nachweis mit Umlagerung, Entlastung, Zwängungen oder einem abweichenden statischen System in den Bauphasen benötigt eine schrittweise Tragwerksanalyse.

Die Schwindkrümmung ergibt sich separat nach 7.21 aus freiem Schwinden, Modulverhältnis und statischem Moment der Bewehrung bezogen auf den jeweiligen ideellen Schwerpunkt. Zustand I und II werden getrennt ausgewertet und anschließend interpoliert. Die Gesamtverkürzung wird je Zeitpunkt einmal berücksichtigt. Die Lastkrümmung und der Schwindanteil bleiben im Bericht getrennt. Bei Überschreitung der Spannungsgrenze für lineares Kriechen bleibt die Bewertung offen.

### Biegelinie und Grenzvergleich

Die Achse wird an sämtlichen geometrischen Wechseln und Profilstationen getrennt. Ein Grundnetz mit höchstens L/64 je Abschnitt wird zusätzlich über den Fehler der Krümmung am Intervallmittelpunkt verfeinert. Zwischen zwei Integrationspunkten gilt eine lineare Krümmung. Die zweite Integration ergibt eine kubische Verschiebung. Die Extremwertsuche berücksichtigt Intervallenden und Nullstellen der Neigung.

Die positive Verschiebung zeigt nach unten. Für die Auflager A und B setzt die Integration die Verschiebung auf der Verbindungslinie fest. Bei durchlaufenden Feldern stammen die negativen Stützmomente aus dem bereits berechneten Tragwerk. Der Rechenkern verteilt Steifigkeiten und Momente im Gesamtmodell nicht neu. Beim Kragarm sind Lage und Drehung an A vorgegeben. Die Überhöhung wird im Feld als Parabel mit dem Scheitel in der Mitte und am Kragarm als Parabel mit waagrechter Anfangstangente angesetzt.

Der Durchhang am Ende und die Änderung seit dem Ausbau werden auf die jeweilige Auflagersehne bezogen. Für die Änderung wird zuerst die Differenz der Biegelinien an jedem Ort gebildet. Erst danach wird der größte Betrag gesucht. Die absolute Bewegung einschließlich Auflagersetzungen steht zusätzlich zur Verfügung. Ein örtlicher Übergang zu einem setzungsunempfindlichen Nachbarbauteil kann andere Grenzen erfordern.

Für Deutschland bietet die Eingabe die allgemeinen Vergleichswerte L/250 und L/500 an. Beim Kragarm kann für den Durchhang L/100 der tatsächlichen Kraglänge angesetzt werden. Der zulässige Durchhang des Nachbarfeldes muss dabei zusätzlich betrachtet werden. Die maßgebenden Projektgrenzen sind zu bestätigen. Für Österreich gibt es keine stillschweigende Übernahme dieser deutschen Vorgaben.

## Geometrievergleich

Der optionale Vergleich nach 7.4.2 verwendet die Nutzhöhe des tatsächlich maßgebenden Netzes und den GZT-Stahlbedarf der beteiligten Dreiecke am Bezugsschnitt. Bei Feldern ist dies die untere Lage in Feldmitte, bei Kragarmen die obere Lage an der Einspannung. An einem Elementwechsel wird der größere Bedarf der angrenzenden Elemente verwendet. Ein gesondert erforderlicher Druckstahl muss angegeben und vorhanden sein.

Die Gleichungen 7.16a und 7.16b liefern den Grundwert. Die Stahlspannungskorrektur nach 7.17 bezieht sich auf den tatsächlich vorhandenen Querschnitt. Bei empfindlichen leichten Trennwänden werden die Längenfaktoren für Spannweiten über 7 m beziehungsweise über 8,5 m bei Flachdecken angewandt. Die fachlich maßgebende Richtung muss belegt sein. Für zweiachsige Platten ist im Regelfall die kürzere, bei Flachdecken die größere Spannweite zu betrachten.

Für Deutschland gelten die Systembeiwerte der Tabelle 7.4N. Zusätzlich wird auf 35 K und bei empfindlichem Ausbau auf 150 K²/L mit L in Metern begrenzt. Für Österreich erfordert die Option den projektspezifisch belegten K-Wert und eine anwendbare obere Vergleichsgrenze. Ein verfehlter Geometrievergleich weist auf die Notwendigkeit des direkten Nachweises hin. Er ist allein keine rechnerische Überschreitung des tatsächlich bestimmten Durchhangs.

## Grenzen und Interpretation

- Die Auswertung setzt eine horizontale Platte mit gleichbleibender Dicke, kleine Verformungen und überwiegende Biegung voraus. Sie berücksichtigt die Grundbewehrung im Verbund. Schubverformung, Kontakt, Brand, große Verformungen, Spannbeton, Temperaturgradienten, Differenzschwinden und eine neue globale Gleichgewichtsiteration sind nicht enthalten.
- Bei einem schrägen Streifen wird jeder tatsächlich gekreuzte Stab für eine zylindrische Vergleichsbiegung mit dem Betrag des Richtungskosinus hoch drei gewichtet. Zwei Faktoren folgen aus der Längsdehnung, der dritte aus der Kraftprojektion. Das ist eine zusätzliche Modellannahme. Die Biegeschlankheit wird nur entlang einer Bewehrungsachse verglichen.
- Querbiegung, Drillmomente, Membranschub, gegensinnige Biegung über die Breite und offene Schnitte werden gesondert gekennzeichnet. Die Streifenauswertung erzeugt keine äquivalente Wood-Armer-Last für den Gebrauchszustand. Ein örtlicher Mittelwert kann die Rissbildung an den Rändern unterschätzen.
- Die Umrechnung einer zweidimensionalen Schalenlösung in einzelne Streifen bildet die Querkopplung, die Verteilung der Risse und die Änderung des Tragverhaltens nach dem Aufreißen nicht vollständig ab. Eine normgerechte Gesamtbewertung setzt gegebenenfalls eine eigenständige nichtlineare Plattenrechnung voraus. Aus dem Export ergibt sich keine Freigabe.
- Das Modell prüft bis zu 48 Streifen gemeinsam. Mehr als 4096 geometrische Wechsel pro Achse, sehr große Schnittmengen und mehr als 160.000 ausgewertete Integrationsstellen führen zu einer ausdrücklichen Meldung.

## Nachvollziehbarkeit und Prüfung

Die HTML-Ausgabe enthält Grundriss, Biegelinien, Zeitkennwerte, Abschnitte der Bewehrung, lokale Risszustände und Extremstellen. Die Felder in `members[].result.verformung` der JSON-Ausgabe enthalten zusätzlich die Dreiecksanteile, die simultanen Schnittwerte und das Integrationsprotokoll. Die Einträge in `kurve[].w` und `extrem` sind in der Reihenfolge Kurzzeit, Ausbau, Endzustand, Änderung seit Ausbau, Schwindanteil, absolute Endbewegung und absolute Änderung gespeichert. Für SLS_CHAR und SLS_FREQ ist nur der erste Wert anwendbar. Diese Sätze sind eigenständige Kurzzeitvergleiche. Grenzvergleiche erfolgen für die quasi-ständigen Kombinationen.

Die Prüfungen umfassen das konstante Moment am Feld und Kragarm, die Einzellast in Feldmitte, einen gerissenen Querschnitt, das Zeitmodell mit später aufgebrachter Last, eine nur teilweise angeschnittene Öffnung und den Übergang zwischen Dreiecken. Die Integrationsprüfung verwendet bei gesetztem `REBAR_PLATTENVERFORMUNG_ORDNER` je Land `Platte.kplan` und `Deckung/Bewehrung.json`. Sie schreibt die drei Dateien nur in den Unterordner `Verformung`, liest den Entwurf erneut ein und vergleicht den vollständigen Verformungsteil mit der Neuberechnung. Mit `REBAR_PLATTENVERFORMUNG_NUR_PRUEFEN` bleiben die Verzeichnisse unverändert. Die ergänzten Klima-, Stütz- und nationalen Projektangaben in diesen Prüffällen sind synthetisch.

## Quellen

- [EN 1992-1-1 im Niedersächsischen Ministerialblatt](https://www.niedersachsen.de/download/80807/Nds._MBl._Nr._37_2012_vom_30.10.2012_Anlagenband_37g.pdf) für Festigkeitsentwicklung, Kriechen und Schwinden, Verformungsgrenzen, Biegeschlankheit und Krümmungsintegration nach 3.1.2, 3.1.4, 7.4 und Anhang B.
- [Deutscher nationaler Anhang mit Änderungen](https://www.niedersachsen.de/download/140002/Nds._MBl._Nr._3_2019_vom_24.01.2019_Anlagenband_1-Teil_1.pdf) sowie DIN EN 1992-1-1/NA:2013-04 mit NA/A1:2015-12, insbesondere die Ergänzungen zu 7.4.1, 7.4.2 und 7.4.3 und die Einordnung von Anhang B.
- [ÖNORM B 1992-1-1, Ausgabe 2018-01-01](https://www.austrian-standards.at/de/shop/onorm-b-1992-1-1-2018-01-01~p2354378). Die öffentliche Ausgabeninformation belegt nicht alle österreichischen Festlegungen. Die Projektverantwortlichen müssen die Anwendung der ersten EC2-Generation, nationale Ergänzungen und Projektgrenzen anhand der maßgebenden Fassung prüfen.
