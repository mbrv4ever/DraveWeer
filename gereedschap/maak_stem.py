# Maakt alle Leon-stukjes voor DraveWeer (neuvoice, eenmalig). Draaien: py -3.10 maak_stem.py
# Uitvoer: stem\<sleutel>.pcm  (ruwe 16-bit mono 22050 Hz, stilte voor en achter weggehaald)
# De Rust-app plakt deze stukjes aan elkaar tot zinnen ("Vertel het weer").
import os, sys, numpy as np
from neuvoice import TTS

HERE = os.path.dirname(os.path.abspath(__file__))
UIT = os.path.join(HERE, "stem"); os.makedirs(UIT, exist_ok=True)
RATE = 22050

EENHEDEN = ["nul", "één", "twee", "drie", "vier", "vijf", "zes", "zeven", "acht", "negen", "tien", "elf", "twaalf",
            "dertien", "veertien", "vijftien", "zestien", "zeventien", "achttien", "negentien"]
TIENTAL = {2: "twintig", 3: "dertig", 4: "veertig", 5: "vijftig", 6: "zestig", 7: "zeventig", 8: "tachtig", 9: "negentig"}

def woord(n):
    if n < 20: return EENHEDEN[n]
    if n < 100:
        t, e = divmod(n, 10)
        if e == 0: return TIENTAL[t]
        eenh = {1: "een", 2: "twee", 3: "drie"}.get(e, EENHEDEN[e])
        verb = "ën" if eenh.endswith("e") else "en"
        return eenh + verb + TIENTAL[t]
    if n == 100: return "honderd"
    return "honderd" + woord(n - 100)

ZINNEN = {
    # openingen en verbindingswoorden
    "nu_is_het": "Het is nu",
    "graden": "graden",
    "graad": "graad",
    "min": "min",
    "en": "en",
    "met": "met",
    "tot": "tot",
    "kmu": "kilometer per uur",
    "mm": "millimeter",
    "vandaag": "Vandaag",
    "morgen": "Morgen",
    "max_is": "Het wordt maximaal",
    "geen_weer": "Ik heb nog geen weer. Zoek eerst een plaats.",
    # wind
    "storm": "storm", "zware_storm": "zware storm", "zeer_zware_storm": "zeer zware storm",
    "stormachtige_wind": "stormachtige wind", "harde_wind": "harde wind", "vrij_krachtige_wind": "vrij krachtige wind",
    "kans_op_storm": "kans op storm",
    "zeer_zware_windstoten": "zeer zware windstoten", "zware_windstoten": "zware windstoten", "harde_windstoten": "harde windstoten",
    # neerslag
    "veel_regen": "veel regen", "veel_sneeuw": "veel sneeuw", "flink_wat_regen": "flink wat regen", "flink_wat_sneeuw": "flink wat sneeuw",
    "af_en_toe_sneeuw": "af en toe sneeuw", "buien": "buien", "af_en_toe_regen": "af en toe regen", "kans_op_een_bui": "kans op een bui",
    "en_droog": "en droog",
    # extra
    "kans_op_onweer": "Kans op onweer", "met_hagel": "met hagel", "kans_op_vorst_en_gladheid": "Kans op vorst en gladheid",
    "kans_op_vorst": "Kans op vorst", "tropisch_warm": "Tropisch warm", "zomers_warm": "Zomers warm",
}
# soort weer (WMO-code), zoals in de app
WMO = {0: "helder", 1: "overwegend helder", 2: "half bewolkt", 3: "bewolkt", 45: "mistig", 48: "mist met rijp",
       51: "lichte motregen", 53: "motregen", 55: "dichte motregen", 56: "lichte ijzel", 57: "ijzel",
       61: "lichte regen", 63: "regen", 65: "zware regen", 66: "lichte ijsregen", 67: "ijsregen",
       71: "lichte sneeuw", 73: "sneeuw", 75: "zware sneeuw", 77: "sneeuwkorrels",
       80: "lichte buien", 81: "buien", 82: "zware buien", 85: "lichte sneeuwbuien", 86: "sneeuwbuien",
       95: "onweer", 96: "onweer met lichte hagel", 99: "onweer met hagel"}
for c, s in WMO.items(): ZINNEN[f"w_{c}"] = s
ZINNEN["w_x"] = "wisselend"
for n in range(0, 161): ZINNEN[f"n_{n}"] = woord(n)

# alleen deze sleutels opnieuw maken? (python maak_stem.py n_25 storm)
alleen = set(sys.argv[1:])

def trim(x, drempel=0.02, rand=0.03):
    # x is al genormaliseerd (piek 0.85)
    z = np.where(np.abs(x) > drempel)[0]
    if len(z) == 0: return x
    r = int(rand * RATE)
    return x[max(0, z[0] - r): min(len(x), z[-1] + r)]

def naar_rate(x, sr):
    if sr == RATE: return x
    n = int(round(len(x) * RATE / sr))
    return np.interp(np.linspace(0, len(x) - 1, n), np.arange(len(x)), x)

tts = TTS(auto_download=True)
stijl = tts.get_voice_style("Leon")
klaar = 0
for sleutel, tekst in ZINNEN.items():
    if alleen and sleutel not in alleen: continue
    wav, _ = tts.synthesize(tekst, voice_style=stijl, total_steps=8, speed=0.95, lang="nl")
    x = np.asarray(wav, dtype=np.float32).flatten()
    x = naar_rate(x, tts.sample_rate)
    pk = np.abs(x).max()
    if pk > 0: x = x * (0.85 / pk)
    x = trim(x)
    (np.clip(x, -1, 1) * 32767).astype("<i2").tofile(os.path.join(UIT, sleutel + ".pcm"))
    klaar += 1
print("klaar:", klaar, "stukjes in", UIT)
