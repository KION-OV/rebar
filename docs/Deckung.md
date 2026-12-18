# Dauerhaftigkeit und Betondeckung

Dieses Rechenmodul behandelt bewehrte Bauteilseiten nach EN 1992-1-1 der ersten Generation. Es verarbeitet Stützen, Balken, Platten und Wände mit mehreren gleichzeitig wirkenden Expositionsklassen. Die Bemessung betrifft die vorgegebene Bewehrung und Mischung.

## Modell und Eingabe

Der Aufrufer übergibt das Land DE oder AT, das Bundesland, eine eindeutige Bauteilbezeichnung und die Bewehrung je Seite. Die Namen der Seiten müssen innerhalb des Bauteils eindeutig sein.

* `ist_mm` ist der geplante Abstand der Betonoberfläche zur nächsten Außenkante der Bewehrung. Bei einem Bündel zählt dessen Außenumfang, beim Hüllrohr dessen Außenwand.
* `staebe_mm` enthält die Durchmesser in fester Reihenfolge, darunter etwa zuerst der Bügel und danach die Längsbewehrung. Ein Bündel wird über einen Leitstab im Modell und seine zusätzlichen Einzelstäbe im Bündelfeld erfasst. Eine Doppelzählung ist zu vermeiden.
* `achsabstand_mm` ist die maßgebende, separat ermittelte Achse des Brandschutzvergleichs. Eine fehlende Achse lässt eine aktivierte Brandprüfung offen.
* Ein Rücksprung ist die Differenz der freien Betondeckung eines Stabes zur Deckung des äußersten Stabes. Die Lage kann über `mit_lagen(name, innen)` übernommen werden. `lage(name, innen)` prüft die gespeicherten Werte gegenüber der aktuellen Geometrie mit 0,000001 mm Rechentoleranz. Mindestens eine Lage je Seite hat den Rücksprung null. Modellwerte ersetzen nur den Lagennachweis.
* `abgleich(fck, dg_mm)` vergleicht Zylinderfestigkeit in MPa und gegebenenfalls das Größtkorn in mm mit dem Fachmodell. Die gleiche Festigkeit muss in den angeschlossenen Nachweisen für Tragfähigkeit, Mindestbewehrung und Rissbreite berücksichtigt werden.
* Werden gleiche Stäbe zusammengefasst, muss für jede unterschiedliche Kombination von Durchmesser, Stahlart und Lage der ungünstigste Rücksprung enthalten sein. Ohne Rücksprung setzt die Rechnung alle Stäbe außen an.

Die Exposition wird je Seite begründet. Expositionsklassen lassen sich auf noch unbelegte Seiten übertragen. Rücksprünge, Brandachsen und Schutzmaßnahmen bleiben seitenspezifisch. Der Rechenstand speichert die Norm- und Projektbelege, die Betonspezifikation und einen datierten Prüfvermerk. Ein SHA-256-Wert bindet diesen Vermerk an den Rechenstand, die vollständigen Eingaben und das Bauteil. Eine Änderung der Werte, der Zuordnung oder der Geometrie führt zu einer offenen Prüfung. Er ist keine digitale Signatur.

## Rechenweg

1. Jede Oberfläche benötigt eine Korrosionseinstufung. X0 schließt weitere Angriffe aus. XC, XD und XS liefern jeweils einen eigenen Beitrag zur Dauerhaftigkeit. XF und XA wirken auf die Mischung. Für XM wird der Abrieb über Opferbeton oder einen gesonderten Nachweis berücksichtigt.
2. Je Klasse werden die erforderliche Festigkeit und die belegten Mischungsgrenzen mit der gemeinsamen Betonspezifikation verglichen. Das Bauteil muss alle Grenzwerte gleichzeitig einhalten. Fehlende Angaben und rechnerische Überschreitungen werden getrennt ausgegeben.
3. Der Verbundwert wird je Stab, Bündel oder Hüllrohr bestimmt. Für ein Bündel gilt der Vergleichsdurchmesser aus der Quadratwurzel der Summe aller Durchmesserquadrate. Die Prüfung umfasst die Anzahl, das Durchmesserverhältnis, den Vergleichsdurchmesser und die deutschen Zusatzgrenzen. Für Betonstahl mit Größtkorn über 32 mm kommen 5 mm hinzu. Für Leichtbeton werden die Regeln aus 11.4.2 berücksichtigt.
4. Die Mindestdeckung ergibt sich aus dem größten Wert für Verbund, Dauerhaftigkeit einschließlich der jeweils anwendbaren Zu- und Abschläge sowie der Untergrenze von 10 mm. Es folgen ausgewiesene Zuschläge für die Oberfläche, möglichen Verschleiß und zusätzliche Projektanforderungen.
5. Der Nennwert umfasst für jeden konkurrierenden Nachweis dessen eigenes Vorhaltemaß. Bei unebenem Untergrund wird der größere Wert aus tatsächlicher Unebenheit und vorgeschriebenem Mindestzuschlag addiert. Der größte Nennwert abzüglich des jeweiligen Stabrücksprungs ergibt die maßgebende Anforderung an die Außenlage.
6. Das erforderliche Verlegemaß berücksichtigt zusätzliche Projektbedingungen und gegebenenfalls den Brandachsabstand bei unveränderter relativer Lage der Stäbe. Ein optionales Planraster rundet nach oben. Der Vergleich nutzt ungerundete Werte, zusätzlich zum direkten Vergleich der Brandachse.

**Rechenbeispiel.** Bei XC2, Normalbeton, Größtkorn 16 mm und einem außenliegenden Stab mit 24 mm Durchmesser ergeben sich nach dem deutschen Regelprofil ohne Ermäßigungen 24 mm Mindestdeckung für Verbund und 20 mm für Dauerhaftigkeit. Für den Verbund folgen 34 mm und für die Dauerhaftigkeit 35 mm. Der Nennwert beträgt somit 35 mm.

## Deutschland

Die [deutsche Grundnorm](https://www.niedersachsen.de/download/80807/Nds._MBl._Nr._37_2012_vom_30.10.2012_Anlagenband_37g.pdf) wird mit dem [nationalen Anhang und seiner Änderung](https://www.niedersachsen.de/download/140002/Nds._MBl._Nr._3_2019_vom_24.01.2019_Anlagenband_1-Teil_1.pdf) angewandt. Zugrunde liegen DIN EN 1992-1-1:2011-01 mit A1:2015-03 sowie NA:2013-04 mit NA/A1:2015-12.

* Für die Exposition gelten 4.2 und Tabelle 4.1 einschließlich der Feuchtigkeitsklasse. Für bewehrtes X0 ist die Luftfeuchte zu belegen. Bei Dach- und Verkehrsflächen mit Chlorideintrag ist das Schutzkonzept für Risse anzugeben.
* Für die Dauerhaftigkeit gelten 4.4.1.2 und die Tabellen 4.3DE bis 4.5DE. Der Ansatz S3 deckt den Bezugszeitraum von 50 Jahren ab. Bei kürzerer Nutzungsdauer wird keine Minderung angesetzt. Längere Zeiträume benötigen eine belegte Projektregel mit einem ausdrücklich gewählten Zuschlag. Ein Festigkeitsabzug setzt unter anderem die dokumentierte Zuordnung zum Wasserzementwert voraus.
* Der geänderte Absatz 4.4.1.2 (8) der NA/A1 ist berücksichtigt. Eine Beschichtung führt zu keiner pauschalen Reduzierung. Ein Abzug für nichtrostenden Stahl benötigt die zugehörige Zulassung.
* Vorhaltemaße nach 4.4.1.3 werden je Nachweis gebildet. Eine besondere Qualitätskontrolle kann die Vorhaltemaße um 5 mm verringern. Die weitergehende Fertigteilregel nach NA.10.4 benötigt eine überwachte Herstellung mit Endmessung und Aussortieren mangelhafter Teile.
* Die indikative Mindestfestigkeit wird nach E.1DE bestimmt. Abminderungen für Luftporen und langsame Erhärtung werden getrennt bewertet und nicht kombiniert. Für die XF4-Sonderfälle sind die Herstellungsbedingungen nachzuweisen. Große Einzelstäbe, Bündel, Spannstahl und Hüllrohre benötigen die jeweils angegebenen Zusatznachweise nach 3.4, 4.4, 8.8 und 8.9.

### Betonspezifikation

Für die im Projekt vereinbarte Ausgabe gelten die eingetragenen Grenzwerte je Expositionsklasse. Fehlen einzelne Grenzwerte, lässt sich die externe fachliche Prüfung der betreffenden Eigenschaften mit konkreter Fundstelle dokumentieren. Der Bericht weist die fehlende rechnerische Einzelprüfung aus.

Der zusätzliche Rechenweg für [DIN 1045-2:2008-08, Anhang F](https://www.niedersachsen.de/download/66447/Nds._MBl._Nr._29_2009_Anlagenband_I.pdf#page=233) ist ausdrücklich zu aktivieren. Diese historische Ausgabe wird nur bei übereinstimmender Projektgrundlage verwendet. Tabellen F.2.1 und F.2.2 liefern für Normalbeton ohne Anrechnung von Zusatzstoffen Grenzwerte für w/z und Zementgehalt, Anforderungen an Luftporen und zusätzliche Kriterien für Verschleiß. Das Programm vergleicht bei Luftporen den Mittelwert und gegebenenfalls den kleinsten Einzelwert. Nicht tabellierte Korngrößen werden nicht interpoliert. Die Zementminderung bei 63 mm Größtkorn ist optional. Strengere Projektgrenzen bleiben wirksam. Für das bewehrte X0 gilt ein ausdrücklicher Vorbehalt wegen Fußnote a der Tabelle F.2.1.

Für andere Ausgaben, Zusatzstoffanrechnung, Zementzulässigkeit, chemische Einstufung, Nachbehandlung und Konformitätsbeurteilung ist die gültige Betonspezifikation gesondert nachzuweisen. Das Modul stellt keine generelle Konformität der Rezeptur fest.

## Österreich

[Austrian Standards](https://www.austrian-standards.at/de/standardisierung/standards-verstehen/eurocodes) dokumentiert die Zuordnung der Eurocodes. Die Katalogstellen für [ÖNORM B 1992-1-1](https://www.austrian-standards.at/de/shop/onorm-b-1992-1-1-2018-01-01~p2354378) und [ÖNORM B 4710-1](https://www.austrian-standards.at/de/shop/onorm-b-4710-1-2018-01-01~p2354946) belegen den jeweiligen Ausgabestand vom 1. Jänner 2018. Die nationalen Zahlentabellen dieser Ausgaben konnten öffentlich nicht vollständig verifiziert werden.

Deshalb sind je Klasse die österreichische Mindestfestigkeit und bei Korrosion die maßgebende Dauerhaftigkeitsdeckung für alle vorhandenen Stahlsorten, das Sicherheitselement und das Vorhaltemaß zu belegen. Hinzu kommen je Seite die Nutzungsdauer, die Begrenzung des Größtkorns, die Bedingungen der Ausführung und je Stab der nationale Verbundwert. Ein ausdrücklich gesetzter Nullwert ist von einem fehlenden Wert unterscheidbar. Projektwerte können die allgemeinen Verbundgrenzen für Betonstahl nicht absenken. Bei zusätzlichen Betonangriffen können beispielsweise XA1L und XA1T mit ihrer jeweiligen Projektanforderung ergänzt werden.

Für ausdrücklich vereinbarte Brückenbauprojekte sind zwei voneinander getrennte Zusatzvorgaben hinterlegt.

* Die [Planungsgrundlagen Brückenbau des Landes Tirol vom 22.04.2021](https://www.tirol.gv.at/fileadmin/themen/verkehr/service/downloads/Planungsgrundlagen_Brueckenbau__Version_22.04.2021.pdf) regeln in Abschnitt 3.1 die Spritzwasserzone und in 3.2 die Korngröße. Bei mehreren Lagen zählt die Anzahl je gleicher Richtung. Der Faktor hängt somit von der Anordnung der Bewehrung ab.
* Das [Planungshandbuch für Brücken im Zuge von Landesstraßen des Landes Oberösterreich vom 15.04.2025](https://www.land-oberoesterreich.gv.at/Mediendateien/Formulare/Dokumente%20SVD%20Abt_BauB/Planungshandbuch_Br%C3%BCcken_2025_Land%20O%C3%96.pdf) legt in 2.6.1 fahrbahnseitige Anforderungen für vertikale Widerlager und aufgehende Bauteile sowie für horizontale Bauteile mit 50 Jahren Nutzungsdauer fest. Geprüft werden die Kurzbezeichnung der Betonsorte und die Deckung.

Beide Optionen setzen die fachliche Zuordnung zur Spritzwasserzone beziehungsweise die ausdrückliche Anwendung der genannten Einzelregel voraus. Für Hochbauten werden diese Auftraggebervorgaben nicht automatisch verwendet. Weitere Anforderungen an Brückentragwerke, insbesondere nach EN 1992-2, sind separat nachzuweisen.

## Ergebnis und Grenzen

`rechnen` gibt bei strukturell ungültigen oder unzulässigen Eingabedaten einen Fehler zurück. Im Ergebnis kennzeichnet `offen` fehlende Nachweise und Grenzen des Verfahrens. `fehler` enthält festgestellte Überschreitungen. Vorläufige Zahlen bei offenen Angaben sind keine abschließend ermittelten Verlegemaße. Das HTML-Fragment und die Oberfläche verwenden denselben Rechengang.

Die Prüfung bildet weder das vollständige Brandschutzverfahren noch die Verankerung von Spannsystemen, Spannglieder ohne Verbund, Sonderfälle an Verbundfugen, die Herstellungskontrolle oder eine Ausführungsfreigabe ab. Die Prüfung der eingeführten Normfassung, der Fundstellen, der Bauwerksbedingungen und der tatsächlichen Stahlgeometrie obliegt den fachlich Verantwortlichen.

Die automatisierten Rechenfälle verwenden ausschließlich synthetische Eingaben. Sie prüfen insbesondere die getrennten Vorhaltemaße, die Änderung der Beschichtungsregel, Stabbündel, Luftgehalt, gemischte Expositionen, das Verlegemaß, regionale Zusatzvorgaben, die Geometriebindung und die getrennte Behandlung offener und überschrittener Anforderungen.
