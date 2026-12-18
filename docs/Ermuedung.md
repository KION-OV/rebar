# Ermüdung von Stahlbetonträgern

Das optionale Profil **6.8 · Ermüdung und Lastkollektive** arbeitet mit nicht vorgespannten, horizontalen Rechteckträgern mit konstantem Vollquerschnitt und einachsiger Biegung. Die erste EC2-Generation ist vom Anwender mit Ausgabe, Land und nationalen Abschnitten zu belegen. Ältere Entwürfe behalten bei inaktiver Prüfung ihre bisherige Serialisierung.

## Eingabe und Kontrolle

1. Im Trägerprofil die tatsächlich maßgebenden Zustände aus STRUCT wählen oder als vollständige lokale Schnittgrößen mit Quelle erfassen. ULS_FAT ist für Stahl und SLS_FREQ für die häufige Betonhülle vorgesehen. Jeder Zustand enthält bereits die Grundlast. Ein einzelnes bewegliches Lastinkrement ist ungeeignet. Lasten und Faktoren nicht ein zweites Mal multiplizieren. Bei Altberichten ist die Einstufung fachlich zu belegen.
2. Materialversuch, Stahlart, Umgebungsbedingungen, temperaturbereinigtes Betonalter bei erster zyklischer Belastung und Zementbeiwert s eintragen. Das Projekt muss die angesetzte Wöhlerlinie für alle betroffenen Durchmesser und Details rechtfertigen.
3. Pro Station und Schnittseite genau ein Kollektiv anlegen. Elementgrenzwerte links und rechts bleiben getrennt. Das Paar für die häufige Hülle muss die Druckspannungen der übrigen ausgewählten häufigen Zustände am selben Ort einschließen. Jeder Stahlklasse zwei vollständige ULS_FAT-Zustände, Quelle und Anzahl der Wechsel über die gesamte Nutzungsdauer zuordnen. Gleiche Paare zusammenfassen. Die Zählung aus Rohzeitreihen erfolgt außerhalb des Moduls.
4. Lasten, Verlegung und Fachbelege bestätigen. Ein geänderter Stand verlangt eine neue Bestätigung. Nicht erfasste ausgewählte Ermüdungsstationen sind offen. Die Ausgabe enthält die gleichzeitigen Kräfte, Spannungen an beiden Enden jedes Wechsels, Teilschäden, Gesamtschäden und den maßgebenden Stahl. Es erfolgt keine Freigabe.

## Rechenweg

Grundlage sind [EN 1992-1-1, 6.8.2 bis 6.8.7](https://www.niedersachsen.de/download/80807/Nds._MBl._Nr._37_2012_vom_30.10.2012_Anlagenband_37g.pdf) und der [deutsche Nationale Anhang, 2.4 und 6.8, Tabelle 6.3DE](https://www.niedersachsen.de/download/140002/Nds._MBl._Nr._3_2019_vom_24.01.2019_Anlagenband_1-Teil_1.pdf). Die Fundstellen ersetzen keine Prüfung der im Projekt geltenden Fassung.

Das elastische Gleichgewicht in Zustand II vernachlässigt Betonzug. Die Berechnung verwendet die einzelnen voll verankerten Stäbe am gewählten Schnitt. Für die zusätzliche Zugbandkraft wird |Vz| cot θfat / 2 auf den Zugflansch verteilt. Die Beträge der Spannungsänderungen aus N/My und Zugband werden konservativ addiert. Für die beiden senkrechten Bügelschenkel gilt σsw = |Vz| / (z cot θfat Asw/s). Der Ansatz verwendet cot θfat = √cot θ nach (6.65). An einem Wechsel der Verlegung gelten die kleinste vorhandene Fläche je Länge und der ungünstigste Biegeeinfluss der benachbarten Bügel einschließlich der Haken. Bei Vorzeichenwechsel der Querkraft wird für die Bügel ein Durchgang durch null berücksichtigt.

In DE gelten für die unterstützten ungeschweißten Stäbe N* = 10⁶, k1 = 5, k2 = 9 und ΔσRsk = 175 MPa bis Ø28. Bei größeren Durchmessern bis 40 mm verlangt das Modul Hochduktilität und setzt 145 MPa an. In korrosiver Umgebung wird ein belegtes reduziertes k2 im Bereich 5 bis unter 9 verlangt. Gebogene Bügel werden mit min(1, 0,35 + 0,026 D/φ) abgemindert. D ist der innere Biegerollendurchmesser. Auf die optionale Erleichterung für bestimmte hohe Bügel wird verzichtet. Die verwendeten deutschen Teilsicherheiten betragen γF,fat = 1, γS,fat = 1,15 und γC,fat = 1,5.

Für eine Klasse mit Hub Δσ ergibt sich der Miner-Anteil n/N* × (Δσ/ΔσRd)^k. Oberhalb des Knicks gilt k1, unterhalb k2. Die Summe muss strikt kleiner als eins sein. Die ausgegebene äquivalente Spannungsbreite bei N* ist die Umkehrung derselben zweigeteilten Bemessungskurve für den Gesamtschaden. Sie ist kein pauschaler Lastmodellfaktor für Brücken. Zusätzlich wird die Stahlspannung gegen die Bemessungsstreckgrenze geprüft.

Beton und die beiden Richtungen der Druckstrebe werden anhand der häufigen Hülle am selben Ort mit (6.76) und (6.77) geprüft. Die Ermüdungsfestigkeit enthält βcc(t0) und den Faktor 1 − fck/250. Für die Druckstrebe wird zusätzlich der nationale Reduktionsbeiwert berücksichtigt. Die Grenzspannung ist hier das Minimum aus 0,9 fcd,fat und 0,5 fcd,fat + 0,45 σmin. Bei Zug wird σmin null. Das ist ein Spannungsnachweis für Beton, keine Miner-Rechnung für Beton.

Für [ÖNORM B 1992-1-1](https://www.austrian-standards.at/de/shop/onorm-b-1992-1-1-2018-01-01~p2354378) liegt nur der Katalogbeleg vor. Nationale Beiwerte, Wöhlerparameter, Detailklassen und Abminderung für Biegung sind daher explizite Projektangaben. Das AT-Profil unterstützt die gemeinsame Kurvenform mit gleichem Knick und gleichen Exponenten für Längsstahl und Bügel. Für abweichende Modelle ist ein gesonderter Nachweis erforderlich.

## Grenzen

Kein Nachweis für Spannstahl, Schweißdetails, mechanische Verbindungen, vorhandene Korrosionsschäden, Hohlquerschnitte, wechselnde Querschnitte, Torsion, Querbiegung, gebogene Längsanker oder Stöße. Die symmetrische Stabanordnung bezieht sich auf die Stegmitte. Der Ansatz setzt normale gerippte Stäbe und wirksame Verankerung voraus. Örtliche Krafteinleitungen, Wechsel innerhalb eines Lastzustands, Kerben und vollständige Auszählung der Betriebsereignisse sind fachlich abzusichern. Die Anwendung erzeugt keine fehlenden Wechsel oder Extrema.
