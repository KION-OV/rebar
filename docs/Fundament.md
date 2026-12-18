# Einzelfundamente

Die Fundamentbemessung in REBAR verarbeitet rechteckige, bewehrte Einzelfundamente mit horizontaler Sohle, konstanter Dicke und einer rechteckigen Lasteinleitungsfläche. Die Stützenmitte darf gegenüber der Sohlenmitte versetzt sein. Der Kontakt wird als starr mit linearer Druckverteilung auf der jeweils aktiven Fläche gerechnet. Der Projektverantwortliche beurteilt die Anwendbarkeit dieses Modells.

## Arbeitsweise

1. Im geöffneten PLAN-Stand ein Fundament anlegen oder einen linearen STRUCT-Bericht einlesen. Mehrere Fundamente im selben Land und Bundesland können gemeinsam bearbeitet werden.
2. Die Fundament- und Stützengeometrie, die Bemessungsgrundlage und das Baugrundmodell prüfen. Das Fundament liegt im lokalen x-y-System mit positiver z-Achse nach oben. Der Ursprung liegt im Mittelpunkt der Fundamentsohle. Punkte in PLAN-Koordinaten sind in Metern definiert, Abmessungen und Betondeckungen in Millimetern.
3. Pro manueller Kombination alle sechs Komponenten der Einwirkung des Überbaus am Sohlenmittelpunkt angeben. Fz ist bei Druck negativ. Die Momente enthalten bereits die Verschiebung zu diesem Bezugspunkt. Die Gewichte des Fundaments und der Erdauflast sowie der Auftrieb sind in diesen Angaben auszuschließen.
4. Bei einer STRUCT-Übernahme die fehlenden Angaben wie Stützenquerschnitt, Beton, Bewehrung und nationale Projektwerte ergänzen. Das Lösen der Bindung übernimmt die Lasten in die manuelle Eingabe. Dann sind Herkunft und Gewichtsausschluss erneut zu prüfen.
5. Oben und unten je ein Netz in beiden Richtungen angeben. Für den maßgebenden Rücksprung jeder Lage die Geometrie in die Deckungsprüfung übernehmen. Alle sechs Bauteilseiten werden separat beurteilt. Durchstanzbügel verändern Lage und Nutzhöhe der Netze. Nach einer Änderung sind die Nachweise erneut abzugleichen.
6. Den Fachstand bestätigen und berechnen. Änderungen der Eingaben oder des PLAN-Bezugs entziehen dem vorherigen Ergebnis die Gültigkeit. HTML und JSON sind für den aktuellen Stand verfügbar. Bestehende Dateien werden beim Export nicht überschrieben.

## Übergabe von STRUCT

Der Import liest das Feld `foundationDesign` im Schema `kionov.footings/1` aus einem Analysebericht oder dessen `result.payload`. Er prüft Projekt, Modell, Revision, Prüfsumme, Momentaufnahme, bestätigten Lauf, EC-Generation, Landeszuordnung und Einheiten. Je Fundament müssen die Fallbezeichnung und die Einwirkungsart zwischen Eingabe und Ergebnis übereinstimmen.

Für `ULS_STR`, `SLS_CHAR`, `SLS_FREQ` und `SLS_QP` werden die Lagerreaktionen aus den Grundlastfällen mit den dokumentierten Faktoren rekombiniert. Die Reaktion des Tragwerks wird mit umgekehrtem Vorzeichen als Fundamentlast angesetzt. Über den Vektor vom Sohlenmittelpunkt zum Angriffspunkt wird das Moment verschoben und in die lokalen Fundamentachsen gedreht. Die Übergabe eines bereits bemessenen Lastsatzes muss mit Faktor 1 erfolgen. Bei einer ausdrücklich manuellen STRUCT-Wirkung wird der globale Kraftsatz am angegebenen Angriffspunkt nachgerechnet.

Der Gewichtsausschluss muss in der Eingabe und je Fall bestätigt sein. `concreteCoverUpliftKN` enthält die drei ungewichteten positiven Beträge. `factors` gilt ausschließlich für diese Beträge. Der Vergleich umfasst die zusätzliche Druckkraft, den Gesamtdruck, die Ausmitten, die Kontaktfläche, die Druckebene und alle vier Eckdrücke. GEO und EQU werden nicht als Tragwerkskombination verwendet. Fehlende Situationen im Vergleich zur Bemessungsgrundlage bleiben offen. Synthetische Daten behalten ihren Prüfhinweis.


## Berechnung

### Sohlkontakt

Aus Stützenkraft, Betoneigengewicht, Boden über der Platte und Wasserdruck folgen die gesamte Normalkraft und die beiden Ausmitten. Auftrieb und die Wichte von trockenem bzw. gesättigtem Boden werden entsprechend dem Wasserstand getrennt berücksichtigt. Die gleichmäßigen Gewichtsanteile gelten über die gesamte Grundfläche.

Die Druckfunktion lautet `q = max(0, q0 + gx·x + gy·y)`. Die drei Ebenenparameter erfüllen das Gleichgewicht der Normalkraft und beider Momente. Außerhalb des Kerns wird das Rechteck an der Nulllinie geschnitten. Die Lösung verwendet die Flächenmomente des aktiven Polygons und eine gedämpfte Iteration in normierten Koordinaten. Abschließend werden die drei Gleichgewichte mit den tatsächlichen Abmessungen geprüft. Kippkante, Zug, fehlender Kontakt und fehlende Konvergenz stoppen die Berechnung.

Die Integration der Schnittgrößen verwendet den Nettodruck. Von der tatsächlichen Sohlpressung wird der gleichmäßige gewichtete Zusatzanteil über der gesamten betrachteten Fläche abgezogen, auch in der klaffenden Fuge. Ein bei der Stützenlast bereits enthaltener Gewichtsanteil wäre damit unzulässig.

### Kragstreifen

Für alle vier Stützenseiten werden die gesamte Auskragung und die beiden äußeren Streifen ausgewertet. Das Programm integriert die angeschnittenen Druckpolygone bis zum freien Rand. Es untersucht die Momentenextrema an den Grenzen und an Nullstellen der Querkraft sowie die Querkraftextrema an den Grenzen und an Nullstellen der Linienlast. Die Extremwerte für obere und untere Zugbewehrung bleiben getrennt.

- Der Biegewiderstand folgt aus dem Rechteckdruckblock, der tatsächlichen Nutzhöhe jeder Lage, der Druckzonenbegrenzung und dem vorhandenen Stahl. Die erforderliche Fläche umfasst den größeren Bedarf aus Biegung, Mindestbewehrung und vorgegebenem Zwang. In Deutschland wird das Rissmoment mit linearer Druckzone und der Stahlspannung fyk aufgenommen.
- Für Querkraft ohne Querkraftbewehrung werden Anschnitt und Schnitt im Abstand d protokolliert. Der Vergleich nutzt die größte betragsmäßige Querkraft ohne auflagernahe Abminderung. Bei zu kurzer Fortführung hinter der Stützenseite entfällt die Anrechnung des Längsstahls im Querkraftwiderstand.
- Die Verankerung der geraden Stäbe folgt dem Kräftegleichgewicht nach 9.8.2.2 und Bild 9.13. Die Teilreaktion wird bis zur kleineren Entfernung aus h/2 und Auskragung integriert. Der Druckknoten liegt 0,15 Stützenbreiten hinter der Vorderkante, der innere Hebelarm beträgt 0,9d. Die Berechnung verwendet das Moment direkt, sodass auch bei einer verschwindenden Teilreaktion keine Division durch null entsteht. Geprüft werden Stahlspannung und verfügbare Länge bis zum tatsächlichen Stabende. Haken der Hauptstäbe, Kopfplatten und günstiger Querdruck werden nicht angerechnet.
- Die Gebrauchstauglichkeit berücksichtigt den gerissenen Streifen, charakteristische Spannungen und die Rissbreite der quasi-ständigen Kombination mit vorgegebenem Kriechen. Rissbreitengrenze, Zwang und Bauzustände erfordern eine Projektgrundlage. Ein Hinweis zur nichtlinearen Kriechberechnung bleibt bei Überschreiten der Druckgrenze bestehen. Die häufige Kombination wird zusätzlich dokumentiert.

### Durchstanzen

Die Suche umfasst geschlossene Rundschnitte mit abgerundeten Ecken vom Stützenrand bis zum kleineren Abstand aus 2d und dem nächsten Fundamentrand. Ein Raster aus 97 Radien grenzt lokale Maxima der Ausnutzung ein. Diese werden anschließend mit goldener Teilung verfeinert. Die mittlere Nutzhöhe und die Längsbewehrungsgrade stammen aus den tatsächlich verlegten unteren Lagen im jeweiligen Stützenband.

Bei vollem Kontakt werden Fläche und Flächenmomente des abgerundeten Rechtecks analytisch bestimmt. Bei Teilkontakt wird der mittlere Bereich am Druckpolygon geschnitten. Die Integration der seitlichen Kreisbögen beginnt an den tatsächlichen Schnittpunkten mit der Nulllinie. Die Restkraft berücksichtigt die anrechenbare Nettoreaktion innerhalb des Rundschnitts. Für die Lasterhöhung werden die Betragsanteile beider Biegemomente mit den jeweiligen Widerstandsmomenten überlagert und gegen den Mindestfaktor sowie einen möglichen höheren Projektwert geprüft. Der Faktor 2d/a berücksichtigt die steileren Druckstreben.

Im deutschen Fundamentmodell tragen die ersten beiden Reihen bei 0,3d und 0,8d gemeinsam die gesamte erhöhte Restkraft ohne Betonanteil. Beide Reihen müssen gleiche Querschnittsflächen haben. Für weitere Reihen wird der Bedarf mit der Restkraft des jeweiligen Schnitts berechnet. Geprüft werden auch Mindeststahl, Schenkel- und Reihenabstände, Druckstrebengrenze und äußerer Umfang. Für den Außenumfang wird die volle Stützenkraft berücksichtigt. Die Bewehrung an der Lasteinleitung erhält zusätzlich einen Vergleich mit dem Mindestmoment der Innenstütze.

## Verlegeplan und Rücklesen

Die Aufteilung folgt der verfügbaren Breite zwischen den Randachsen. Für jede Lage werden die tatsächliche Teilung, die Randstreifen, der Stahlquerschnitt und die Stabenden bestimmt. Die konkrete Lagenfolge und die Bügel verändern die Betondeckung und die wirksame Höhe. Die Bügelliste enthält Biegerollen, Breite, Höhe und Hakenauslauf. Die räumliche Schließung, Einbindung beider Netze und Montage müssen nachgewiesen werden.

HTML zeigt den Fachstand, Bewehrungsskizzen, Einwirkungen, Schnitte und Einzelprüfungen. JSON enthält zusätzlich alle Stabachsen lokal in Millimetern und im PLAN-System in Metern sowie die Eingabe im Schema `kionov.rebar-footing/1`. Beim erneuten Import werden Bezug und Eingabe geprüft. Ergebnisse werden neu berechnet. Die Eingabe kann auch mit dem übrigen REBAR-Projekt in `Bewehrung.json` gespeichert werden.

## Normgrundlage und Anwendung

- [EN 1992-1-1 im Niedersächsischen Ministerialblatt](https://www.niedersachsen.de/download/80807/Nds._MBl._Nr._37_2012_vom_30.10.2012_Anlagenband_37g.pdf) für Baustoffe und die Verfahren nach 6.1, 6.2, 6.4, 7.2, 7.3, 8.2, 8.4 und 9.8.2.
- [Deutscher nationaler Anhang mit Änderungen im Niedersächsischen Ministerialblatt](https://www.niedersachsen.de/download/140002/Nds._MBl._Nr._3_2019_vom_24.01.2019_Anlagenband_1-Teil_1.pdf) und DIN EN 1992-1-1/NA:2013-04 mit NA/A1:2015-12, insbesondere Regeln für Querkraft, Durchstanzen von Fundamenten nach 6.4.4 und 6.4.5, Verbund und Verankerung sowie die Anordnung nach 9.4.3 und 9.8.2.
- [ÖNORM B 1992-1-1, Ausgabe 2018-01-01](https://www.austrian-standards.at/de/shop/onorm-b-1992-1-1-2018-01-01~p2354378). Die öffentlich zugängliche Ausgabeninformation belegt nicht sämtliche nationalen Werte. Für Österreich sind ein projektspezifisches Profil und ein Nachweis der Anwendbarkeit des Rechenmodells erforderlich. Darin stehen unter anderem Sicherheitsbeiwerte, Mindeststahl, Verbund, Querkraft, Rundschnitte, Spannungsgrenzen, Rissabstände und gegebenenfalls das Modell der ersten beiden Bügelreihen. Die Eingabegrenzen prüfen die Plausibilität. Sie bestätigen keine nationale Übereinstimmung. Die Werte der Prüffälle sind synthetisch und ausschließlich für die Softwareprüfung bestimmt.

Das Verfahren ist auf die erste EC2-Generation, Stahlbeton aus Normalbeton bis C50/60, gerade Hauptbewehrung und eine innenliegende Lasteinleitung ausgelegt. Für die landesrechtlich anwendbare Ausgabe, Projektvorgaben und vollständige Lastkombinationen ist ein Fachnachweis erforderlich. Der Export erteilt keine Freigabe.

Die Auswertung deckt keine Baugrundtragfähigkeit, Setzungen, Gleiten, Kippen oder andere geotechnische Nachweise ab. Sie ersetzt auch keine Untersuchung der Boden-Bauwerk-Interaktion, von Kontaktkräften auf geneigter Sohle, Teilrundschnitten an freien Rändern, besonderen Stabwerkmodellen, horizontalem Lastabtrag, Torsion, Stützenanschlüssen oder Durchbrüchen. Ein Ergebnis mit offenen Punkten ist unvollständig. Überschrittene rechnerische Grenzen werden separat ausgewiesen.

## Prüffälle

Die Modulprüfung umfasst einen zentrischen Handfall, ein- und zweiachsige Exzentrizität mit klaffender Fuge, Gewicht und Auftrieb, Drehung der Modellkoordinaten, Durchstanzreihen und einen Vergleich der Rundschnittoptimierung mit 20.000 Radien. Zusätzlich werden unzulässige Kombinationen und Eingabewechsel in der Oberfläche geprüft.

Mit `REBAR_FUNDAMENT_ORDNER` liest die Integrationsprüfung pro Land `DE` und `AT` die Dateien `Platte.kplan` und `Bericht.json`. Sie schreibt die drei Ausgaben nur in den jeweiligen Unterordner `REBAR` und öffnet sie erneut. Eine geänderte Identität, falsche Einheiten, widersprüchliche Reaktionen sowie eine erneute Gewichtung des Bemessungswertes führen im Negativtest zum Abbruch des Imports. Mit gesetztem `REBAR_FUNDAMENT_NUR_PRUEFEN` bleiben die Verzeichnisse unverändert.
