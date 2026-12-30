"""Sökvägarna för verktygen i den här mappen, räknade från repot. MURFOT_UT och MURFOT_TEX flyttar utdata och de målade bilderna."""
import os
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
IN = HERE + '/indata'
UT = os.environ.get('MURFOT_UT', '/tmp/murfot_soder')
TEX = os.environ.get('MURFOT_TEX', UT + '/tex')
os.makedirs(UT + '/bilder', exist_ok=True)
