# Durchstanzen von Flachdecken

Der Nachweis gilt für die erste EC2-Generation, Ortbetonvollplatten konstanter Dicke und von unten stützende Einzelstützen. Die Eingabe muss die Ausgabe, die nationalen Festlegungen und die Geltung im jeweiligen Bundesland belegen. Ein Prüfstand ersetzt weder eine Freigabe noch die übrigen Plattennachweise.

## Arbeiten im Plattenfeld

1. Plattenrand und Öffnungen, Verlegeachsen, obere und untere Lagen sowie die ULS_STR-Kombinationen kontrollieren. Lokale Achskoordinaten in mm verwenden.
2. Land, Ausgabe, Werkstoff und Sicherheiten prüfen. Je Stütze Kennung, Form, Abmessungen und erwartete Lage eingeben. Rechtecke liegen parallel zu den Verlegeachsen.
3. Je Richtung die tatsächlich verankerte mittlere obere Zugbewehrung in mm²/m über die Stützenbreite zuzüglich beidseits 3d belegen. Unterbrechungen, Verankerung und Randverkürzung berücksichtigen. Die eingegebenen Werte dürfen die regelmäßige Lage nicht überschreiten.
4. Je Kombination Originalreaktion vor Abzug in kN, gleichzeitige Momente in kNm um die lokalen Achsen am Schwerpunkt des wirksamen Schnitts und die belegten Momentenbeiwerte k angeben. Bereits gewichtete Werte verwenden. Für asymmetrische Schnitte sind Momententransport, Lastabzug und die Hüllwirkung der Exzentrizität einschließlich Rand und Öffnungen im externen Lastmodell zu belegen. β ist eine Untergrenze für alle untersuchten Umfänge. Auch Nullen ausdrücklich erfassen. Nur bei belegter Zulässigkeit eine entgegenwirkende, gleichmäßig verteilte Last auf belegter Nettofläche abziehen. Sonst q und Fläche null eintragen. Keine pauschale Abminderung in Auflagernähe.
5. Fachangaben bestätigen. Der Prüfwert umfasst Eingabe, Region, Geometrie, Lagen und Fallnamen. Die aufrufende Anwendung muss bei geändertem Rechenlauf mit unveränderten Namen die Bestätigung zurücksetzen. Die Schnittstelle enthält keinen Rechenlauf. Reaktion und Quelle bleiben manuelle Angaben.
6. Bei Bedarf senkrechte Bügelschenkel je Reihe mit Abstand ab Stützenkante, Zahl und Durchmesser eingeben. Seitliche Deckung angeben und nach Änderungen erneut bestätigen. Die Zeichnung ist ein Kontrollbild. Die JSON-Koordinaten des Bilds sind in mm relativ zur Stützenachse.

## Rechenmodell

Grundlage sind [EN 1992-1-1, 6.4 und 9.4.3](https://www.niedersachsen.de/download/80807/Nds._MBl._Nr._37_2012_vom_30.10.2012_Anlagenband_37g.pdf) und der [deutsche Nationale Anhang 2013, insbesondere Seiten 37 bis 44 und 76](https://www.niedersachsen.de/download/140002/Nds._MBl._Nr._3_2019_vom_24.01.2019_Anlagenband_1-Teil_1.pdf). Die Fundstellen belegen die Rechenregeln. Die im Projekt anzuwendende Fassung einschließlich Änderungen ist separat zu klären.

Die mittlere Nutzhöhe folgt aus beiden oberen Achslagen. Der Umfang liegt 2d vom Kopf entfernt. Kreisbögen sind mit 64 Sehnen pro Viertelkreis leicht nach innen angenähert. Der kürzeste wirksame zulässige Weg gewinnt. Freie Kanten zählen nicht. Öffnungen bis 6d und weiter außen durchschnittene Öffnungen reduzieren den Umfang über die Vereinigung ihrer Winkelbereiche. Für beliebige Polygone wird die tangentiale Breite am vorderen Projektionsrand konservativ auf mindestens das geometrische Mittel aus Breite und Tiefe erweitert. Bei Rechteckköpfen wird die Öffnungsnähe konservativ im achsparallelen Abstand ermittelt. Die Nettofläche entsteht aus dem geschlossenen Polygon abzüglich der ausgeschnittenen Lochflächen.

W ist das Linienintegral des absoluten Abstands zur jeweiligen Schwerpunktachse. Aus den beiden Anteilen k |M| u / (V W) entsteht der Zuschlag zu eins, in DE quadratisch kombiniert, bei AT als zusätzliche konservative Betragssumme neben dem Projektwert. Das ersetzt keine gesonderte Ermittlung des maßgebenden β für unsymmetrische Fälle. Bei DE gelten mindestens 1,10, die Abminderung von C bei kleinen Innenstützen und die zusätzliche Begrenzung des Bewehrungsgrads. Für Durchstanzbewehrung gilt nach NCI zu 9.3.2 (1) die Mindestdicke von 200 mm. Die Höchstspannung wird bei u1 gegen 1,4 vRd,c geprüft. Für den Außenumfang wird der deutsche Querkraftansatz nach 6.2.2 verwendet.

Für [ÖNORM B 1992-1-1](https://www.austrian-standards.at/de/shop/onorm-b-1992-1-1-2018-01-01~p2354378) liegt nur der Katalogbeleg vor. Nationalen Text und Geltung im Projekt prüfen. Österreichische Faktoren, Widerstandsgrenzen am Anschnitt und im kritischen Schnitt, Reihenfaktoren und Detailgrenzen sind ausdrücklich zu belegen. Die Prüfung verwendet beide Obergrenzen. Nur Projekte mit passendem Modell nach 6.47, 6.52 und 9.11 eingeben. Softwaregrenzen sind keine nationalen Parameter.

Für die erforderliche Stahlfläche gilt der größte radiale Reihenabstand. In DE werden die ersten beiden erforderlichen Reihen mit 2,5 und 1,4 verstärkt. Je wirksamem Teilweg werden die Schenkel mit halbem Endabstand verteilt. Die Prüfung umfasst Mindestfläche, Abstände, Durchmesser, seitliche Deckung und Überlagerung der Schenkelachsen. Der Außenumfang wird ohne günstigen Lastabzug gesucht. Die äußerste Reihe muss den zulässigen Abstand einhalten.

## Grenzen

Keine Fundamente, Wandenden, Vorspannung, Membrankräfte, Lastumkehr, Teilrundschnitte, hohen Gegenlasten, überlappenden Prüfbereiche, Schrägstäbe oder zugelassenen Spezialprodukte. Rechteckige oder runde Köpfe bis Umfang 12d und Seitenverhältnis 2. Freie Kanten im Prüfbereich müssen gerade und achsparallel sein. Einspringende Ecken und nicht auflösbare Schnitte erfordern ein separates Modell. Bei anderen Plattensystemen oder Wechsel der Normgeneration ist diese Rechnung ungeeignet. Verteilungsbreiten, Biegetragfähigkeit, Abreißbewehrung, Randdetails, Verankerung und die dreidimensionale Kollisionskontrolle bleiben gesonderte Aufgaben.

Als unabhängiger Geometrievergleich dient eine 300-mm-Quadratstütze mit d = 200 mm. Innen beträgt der Sollumfang 1200 + 800π mm, am bündigen Rand 900 + 400π mm und in der bündigen Ecke 600 + 200π mm. Die Testwerte dienen ausschließlich dem Softwareabgleich.
