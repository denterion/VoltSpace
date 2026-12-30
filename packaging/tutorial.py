"""Build the silent offline tutorial from the same cues used by the editor."""
import json
import subprocess
import sys
from pathlib import Path

ffmpeg = sys.argv[1]
frames = ['studio-start', 'studio-schematic', 'bench', 'breadboard', 'studio-led']
tmp = Path('target/tmp')
tmp.mkdir(parents=True, exist_ok=True)
parts = []
for i, (frame, box, ru, en) in enumerate(json.loads(Path('assets/lessons/intro.json').read_text(encoding='utf8'))):
    x, y, w, h = [round(v * 1280 / 560) for v in box]
    cursor = rf"{'{'}\an7\move(40,40,{x+w//2},{y+h//2},0,1200)\p1{'}'}m 0 0 l 0 25 6 19 12 30 17 27 11 16 21 16"
    (tmp / 'intro.ass').write_text(f"""[Script Info]
ScriptType: v4.00+
PlayResX: 1280
PlayResY: 810
[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: Default,Arial,24,&HFFFFFF,&HFFFFFF,&H141414,&H000000,0,0,0,0,100,100,0,0,1,1,0,2,12,12,16,1
[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
Dialogue: 0,0:00:00.00,0:00:05.00,Default,,0,0,0,,{ru}\\N{en}
Dialogue: 1,0:00:00.00,0:00:05.00,Default,,0,0,0,,{cursor}
""", encoding='utf8')
    path = tmp / f'intro-{i}.mp4'
    filters = (f'scale=1280:720,pad=1280:810:0:0:color=0x141b22,'
               f'drawbox=x={x}:y={y}:w={w}:h={h}:color=0x59e5c4:t=3,ass=target/tmp/intro.ass')
    subprocess.run([ffmpeg, '-loglevel', 'error', '-y', '-loop', '1', '-framerate', '12',
                    '-i', f'docs/ui/{frames[frame]}.png', '-vf', filters, '-frames:v', '60',
                    '-an', '-pix_fmt', 'yuv420p', '-c:v', 'libx264', '-preset', 'veryfast',
                    '-crf', '18', '-threads', '4', str(path)], check=True)
    parts.append(f"file '{path.name}'\n")
(tmp / 'intro.txt').write_text(''.join(parts), encoding='utf8')
subprocess.run([ffmpeg, '-loglevel', 'error', '-y', '-f', 'concat', '-i', 'target/tmp/intro.txt',
                '-c', 'copy', '-movflags', '+faststart', 'book/src/voltspace-intro.mp4'], check=True)
