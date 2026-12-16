# Snelgids + Quick guide voor DraveWeer 2.1 (reportlab, Helvetica). Draaien: python3 maak_snelgids.py
import os
from reportlab.lib.pagesizes import A4
from reportlab.platypus import SimpleDocTemplate, Paragraph, Spacer, Image, Table, TableStyle
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib.units import cm

HIER = os.path.dirname(os.path.abspath(__file__))
BLAUW = "#2f6db0"
titel = ParagraphStyle("t", fontName="Helvetica-Bold", fontSize=26, leading=30, textColor=BLAUW)
onder = ParagraphStyle("o", fontName="Helvetica", fontSize=12, leading=15, textColor="#5aa6e0")
kop = ParagraphStyle("k", fontName="Helvetica-Bold", fontSize=19, leading=24, textColor=BLAUW, spaceBefore=10, spaceAfter=3, keepWithNext=1)
tekst = ParagraphStyle("b", fontName="Helvetica", fontSize=12.5, leading=17, leftIndent=12)
regel = ParagraphStyle("r", fontName="Helvetica", fontSize=12.5, leading=17, leftIndent=12)

def gids(taal):
    NL = taal == "nl"
    L = []
    kopblok = Table([[[Paragraph("DraveWeer - " + ("snelgids" if NL else "quick guide"), titel),
                       Paragraph(("Het weer, groot en duidelijk  -  versie 2.1" if NL else "The weather, big and clear  -  version 2.1"), onder)],
                      Image(os.path.join(HIER, "icoon.png"), 2.4 * cm, 2.4 * cm)]], colWidths=[14.2 * cm, 2.8 * cm])
    kopblok.setStyle(TableStyle([("VALIGN", (0, 0), (-1, -1), "MIDDLE"), ("LEFTPADDING", (0, 0), (-1, -1), 0)]))
    L.append(kopblok); L.append(Spacer(1, 6))
    L.append(Image(os.path.join(HIER, "hoofd.png"), 17 * cm, 17 * cm * 1126 / 1402))
    def k(t): L.append(Paragraph(t, kop))
    def p(t): L.append(Paragraph(t, tekst))
    def r(a, b): L.append(Paragraph("<b>%s</b>  -  %s" % (a, b), regel))
    if NL:
        k("Starten")
        p("Dubbelklik DraveWeer.exe. Installeren is niet nodig.")
        p("Typ je woonplaats in het zoekvak en klik op Zoek (of Enter).")
        p("Zijn er meer plaatsen met die naam? Klik dan op de goede bij 'Bedoel je'.")
        L.append(Spacer(1, 4)); L.append(Image(os.path.join(HIER, "zoek_strook.png"), 17 * cm, 17 * cm * 150 / 1418))
        k("Leon vertelt het weer  (nieuw)")
        r("Vertel het weer", "klik op de blauwe knop met het luidsprekertje, of druk op F2")
        p("Leon zegt hoe het nu is, en de verwachting voor vandaag en morgen, met de hoogste temperatuur.")
        r("Stop", "nog een keer klikken (of F2) en Leon houdt op")
        p("De stem zit in het programma zelf: er gaat niets over internet.")
        k("Wat zie je?")
        r("Bovenaan", "temperatuur, het weer, gevoel, zon op en onder")
        r("Drie meters", "temperatuur, wind (pijl = waar hij vandaan komt), en vocht")
        r("Het weer in gewone taal", "vandaag en morgen")
        p("Oranje rand = let op: storm of onweer. Gele rand = let op: wind of vorst.")
        r("Grafiek", "de komende 24 uur (gele lijn) met kans op regen (balkjes)")
        r("Komende dagen", "wijs een dag aan met de muis voor de uitleg")
        k("Favorieten")
        r("Bewaar", "zet de plaats die je ziet bij je favorieten")
        r("Favorieten", "kies snel een bewaarde plaats")
        r("Uit favorieten", "haalt de plaats weer weg")
        p("Hij onthoudt de laatste plaats: de volgende keer begint hij daar.")
        k("Systeemvak")
        p("Klik je op het kruisje, dan gaat DraveWeer naar het systeemvak (rechts onderin, naast de klok). Daar zie je de temperatuur als icoontje.")
        r("Klik op het icoontje", "venster weer open")
        r("Rechtsklik", "Openen, Ververs of Afsluiten")
        p("Hij ververst vanzelf elke 10 minuten. F5 of de knop met de pijl = nu.")
        k("Goed om te weten")
        p("Weergegevens: Open-Meteo (gratis, zonder account, zonder reclame).")
        p("Je favorieten staan in draveweer_cfg.json naast het programma (draagbaar).")
        p("DraveWeer opent maar een keer; nog eens starten haalt het venster naar voren.")
        p("Gratis (donationware). Steun: paypal.me/roger076  -  service@dravenlock.nl")
        p("(C) 2026 Dravenlock - Roger &amp; Claudio - GNU GPL v3.0")
        uit = "DraveWeer-Snelgids.pdf"
    else:
        k("Getting started")
        p("Double-click DraveWeer.exe. No installation needed.")
        p("Type your town in the search box and click Search (or Enter).")
        p("More places with that name? Click the right one under 'Did you mean'.")
        k("Leon reads the weather  (new, Dutch only)")
        p("On a Dutch Windows, a blue button 'Vertel het weer' (or F2) lets the Dutch voice Leon read the weather of now, today and tomorrow. Click again to stop. The voice is built into the program; nothing goes over the internet.")
        k("What you see")
        r("Top", "temperature, weather, feels-like, sunrise and sunset")
        r("Three gauges", "temperature, wind (arrow = where it comes from), and humidity")
        r("The weather in plain words", "today and tomorrow")
        p("Orange border = storm or thunder. Yellow border = wind or frost.")
        r("Graph", "the next 24 hours (yellow line) with chance of rain (bars)")
        r("Coming days", "point at a day for the explanation")
        k("Favourites")
        r("Save", "adds the place you see to your favourites")
        r("Favourites", "quickly pick a saved place")
        r("Remove", "takes the place off the list")
        p("It remembers the last place and starts there next time.")
        k("System tray")
        p("Click the cross and DraveWeer goes to the system tray (bottom right, next to the clock), showing the temperature.")
        r("Click the icon", "window opens again")
        r("Right-click", "Open, Refresh or Quit")
        p("It refreshes every 10 minutes. F5 or the arrow button = now.")
        k("Good to know")
        p("Weather data: Open-Meteo (free, no account, no ads).")
        p("Favourites are stored in draveweer_cfg.json next to the program (portable).")
        p("DraveWeer opens only once; starting it again brings the window forward.")
        p("Free (donationware). Support: paypal.me/roger076  -  service@dravenlock.nl")
        p("(C) 2026 Dravenlock - Roger &amp; Claudio - GNU GPL v3.0")
        uit = "DraveWeer-QuickGuide.pdf"
    SimpleDocTemplate(os.path.join(HIER, uit), pagesize=A4, leftMargin=2 * cm, rightMargin=2 * cm, topMargin=1.4 * cm, bottomMargin=1.4 * cm,
                      title="DraveWeer", author="Dravenlock").build(L)
    print("klaar", uit)

gids("nl"); gids("en")
