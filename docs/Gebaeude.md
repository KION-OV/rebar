# Platten und Wände gemeinsam bemessen

In **Platten und Wände** das PLAN-Projekt öffnen und den STRUCT-Bericht der gleichen Revision einlesen. REBAR ordnet Wandobjekte und die separat in PLAN gespeicherten Geschoss- und Dachplatten zu. Jede Fläche behält ihre eigene Kennung, Geometrie, Schalenachsen, Dicke und alle zugehörigen Kombinationen.

## Übernahme

* Modell, Projekt, Stand, Quellbezug, örtliche Achsen, Material und Kombinationen prüfen. Für Platten wird die zurückgerechnete Kontur mit dem Umriss in PLAN verglichen. Auch Treppenöffnungen, Höhenbezug und Dicke müssen passen. Umgekehrte Umlaufrichtung und verschobener Anfangspunkt ändern die Kontur nicht. Eine geometrische Abweichung bleibt ein Importhindernis.
* Tragende Holz- und Mauerwerksschalen gehören zu eigenen Nachweisen. Ein fehlgeschlagener Holz- oder Mauerwerksnachweis macht daraus keine Betonplatte.
* Pro Feld gelten höchstens 40.000 simultane Element- und Kombinationssätze, je Import insgesamt 160.000. Die Größenobergrenze für Bericht und REBAR-Entwurf beträgt jeweils 128 MiB. Bei einer Grenzüberschreitung bleibt der alte Entwurf erhalten. Eine Stichprobe einzelner Lastfälle kann den Gesamtlauf nicht ersetzen.

## Arbeitsablauf

1. In einer repräsentativen Fläche die EC2-Eingabe mit dem bestätigten nationalen Stand, Material, Exposition, Stahl, Betondeckung, Zwang, Nachweisgrenzen und den vier Lagen vervollständigen. Querschnitt und Eingabestand bestätigen.
2. **Gesamtmodell → Gleiche auswählen** ermittelt passende Bauteile desselben STRUCT-Laufs. Übereinstimmen müssen auch Bericht, Ausgangsmodell, Baustoff, Dicke, Land, Region, Grundlage und Flächentyp. Automatische Plattengruppen sind auf nach oben orientierte horizontale Flächen begrenzt. Bereits bearbeitete Ziele sind zunächst ausgenommen.
3. Gefilterte Zeilen können ausgewählt bleiben. Vor **Vorlage auf Auswahl übertragen** die Anzahl und alle gewählten Ziele prüfen. Die Vorlage überträgt EC2-Eingaben, Stahl und Bearbeitung. Örtliche Winkellage, erste Staborte, Auflager und ergänzende Fachnachweise bleiben bei der jeweiligen Fläche. Alle geänderten Eingaben sind anschließend unbestätigt.
4. Achsen, Bewehrungsseiten, Gültigkeit der Quellen, Exposition, Verankerung und Zwangsfälle je Bauteil abgleichen. Nur geprüfte Flächen auswählen und bestätigen. Ein Fehler stoppt die gesamte Übernahme bzw. Bestätigung. Auch nach erfolgreicher Bestätigung können Querschnitts-, Geometrie- und Ausführungsprüfungen scheitern.
5. **Alle Flächen berechnen** läuft im Hintergrund. Die Ergebnisliste führt pro Bauteil zu Materialmenge, Anzahl, offenen Angaben oder Überschreitungen. Die Kennung öffnet das betroffene Bauteil. Einen geänderten Stand erneut rechnen. Der gemeinsame Export enthält nur die zu diesem Stand neu geprüften Daten.

Unveränderte FEM-Daten werden zwischen Bearbeitungsständen im Arbeitsspeicher gemeinsam verwendet. Schreibzugriffe trennen die Daten vor der Änderung. Beim Speichern stehen die vollständigen Lasten und Elemente weiterhin in der REBAR-Datei. Bei einem neuen PLAN- oder STRUCT-Stand muss die Zuordnung erneut geprüft werden.

## Einordnung des Hausvergleichs

Der lokale Vergleich verwendet 21 Wände und vier Platten eines PLAN-Hauses. Die vier Eingabegruppen sind Beispiele mit angenommenen Material-, Last- und Bewehrungsangaben. Der Lauf mit 0,75 m Zielweite umfasst 3.032 Dreiecke und zehn Kombinationen. Bei 0,40 m sind es 10.362 Dreiecke und 103.620 Element- und Kombinationssätze. Die zugrunde gelegten Raster ergeben bei beiden Netzen 6.446 Stäbe und 31.511,81 kg Grundbewehrung. Die lokal maßgebenden Widerstände und Rissprüfungen hängen vom Netz ab. In beiden Ländern bleiben Überschreitungen und offene Detailnachweise. Dieser Mengenvergleich ist keine Bestellliste oder Ausführungsfreigabe.
