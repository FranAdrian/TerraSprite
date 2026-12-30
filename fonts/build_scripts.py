"""Build compact, shaped egui glyphs from Noto (SIL OFL). Only needed for catalog edits."""
from pathlib import Path
import re
import sys

out = Path(__file__).resolve().parent
root = out.parent
sys.path.insert(0, str(root/'target/font-tools'))
import uharfbuzz as hb
from fontTools.fontBuilder import FontBuilder
from fontTools.ttLib import TTFont
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.transformPen import TransformPen

# egui 0.31 positions scalar glyphs without GSUB/GPOS. Pre-shape the finite
# vocabulary of interface strings, never filenames or user data.
text = (root/'locales/ui.txt').read_text(encoding='utf8') + ' 简体中文 हिन्दी العربية বাংলা '
scripts = {'Arabic': '[\u0600-\u06ff]', 'Devanagari': '[\u0900-\u097f]', 'Bengali': '[\u0980-\u09ff]'}
glyphs = {'.notdef': TTGlyphPen(None).glyph()}
metrics = {'.notdef': (600,0)}
cmap = {}
words = []
licenses = []
for script, pattern in dict(scripts, SC='[\u3000-\u303f\u3400-\u9fff\uff00-\uffef]').items():
    path = root/'target/font-source'/(script+'.ttf')
    font = TTFont(path)
    source = font.getGlyphSet(location={'wght':500})
    licenses.append(font['name'].getDebugName(0))
    face = hb.Face(path.read_bytes())
    shaper = hb.Font(face)
    shaper.set_variations({'wght':500})
    scale = 1000/face.upem
    units = sorted(set(re.findall(pattern + ('' if script == 'SC' else '+'),text)))
    if script == 'SC':
        # Include common simplified Chinese for dynamic in-game names.
        common = {bytes([lead,trail]).decode('gb2312', errors='ignore')
                  for lead in range(0xb0,0xf8) for trail in range(0xa1,0xff)}
        units = sorted(set(units) | (common - {""}))
    for word in units:
        if script == 'SC':
            code = ord(word)
        else:
            code = 0xe000 + len(words)
            assert code <= 0xf8ff
            words.append(word)
        buf = hb.Buffer()
        buf.add_str(word)
        buf.guess_segment_properties()
        hb.shape(shaper,buf)
        pen = TTGlyphPen(None)
        x = 0
        for info,pos in zip(buf.glyph_infos,buf.glyph_positions):
            assert info.codepoint, word
            shape = DecomposingRecordingPen(source)
            source[font.getGlyphName(info.codepoint)].draw(shape)
            shape.replay(TransformPen(pen, (scale,0,0,scale,(x+pos.x_offset)*scale,pos.y_offset*scale)))
            x += pos.x_advance
        name = f'uni{code:04X}'
        cmap[code] = name
        glyphs[name] = g = pen.glyph()
        g.recalcBounds(None)
        metrics[name] = (round(x*scale), g.xMin)
    print(script,len(units))
fb = FontBuilder(1000,isTTF=True)
fb.setupGlyphOrder(list(glyphs))
fb.setupCharacterMap(cmap)
fb.setupGlyf(glyphs)
fb.setupHorizontalMetrics(metrics)
fb.setupHorizontalHeader(ascent=950,descent=-250)
fb.setupNameTable({'familyName':'TerraSprite Scripts','styleName':'Regular',
    'uniqueFontIdentifier':'TerraSprite Scripts 1','fullName':'TerraSprite Scripts',
    'psName':'TerraSpriteScripts-Regular', 'copyright':'\n'.join(licenses),
    'licenseDescription':'SIL Open Font License 1.1','licenseInfoURL':'https://openfontlicense.org/'})
fb.setupOS2(sTypoAscender=950,sTypoDescender=-250,usWinAscent=1200,usWinDescent=650)
fb.setupPost()
fb.setupMaxp()
fb.font.recalcTimestamp = False
fb.font['head'].created = fb.font['head'].modified = 3800000000
fb.save(out/'TerraSpriteScripts.ttf')
(out/'words.txt').write_bytes(('\n'.join(words)+'\n').encode('utf8'))
