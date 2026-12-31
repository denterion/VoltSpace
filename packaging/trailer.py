"""Edit native VoltSpace captures into the 32-second Russian trailer.

Run from repository root with Python 3 and FFmpeg (libass, libx264).
Pass ffmpeg path and an original 32 s soundtrack as arguments.
Run ui_capture in fresh target/tmp/a16-<scene> directories with --<scene>
for split, repair, scope and logic-split. Use --ntc --preview in ntc-preview,
--led --orbit in led-orbit and --flow --orbit in flow-orbit.
Writes an MP4 in dist.
"""
import subprocess
import sys
from pathlib import Path

ff, score = sys.argv[1:]
work = Path("target/tmp")
out = Path("dist/VoltSpace-Alpha16-Trailer-RU.mp4")
shots = [
    ("led-orbit", None, "", ""),
    ("split", (221, 100, 1420, 662, 283, 149, 1290), "СХЕМА", "Одна цепь в двух видах"),
    ("repair", (380, 244, 736, 344, 547, 211, 520), "МОНТАЖ", "Найдите обрыв и выберите гнездо для перемычки"),
    ("ntc-preview", (92, 83, 1064, 496, 96, 142, 897), "ИЗМЕРЕНИЕ", "Измерьте напряжение на термисторе"),
    ("scope", (4, 60, 1370, 640, 12, 72, 1180), "ОСЦИЛЛОГРАФ", "Сравните сигналы четырёх каналов"),
    ("logic-split", (235, 219, 1400, 652, 235, 423, 1390), "ЛОГИКА", "Проследите за каждым переключением счётчика"),
    ("flow-orbit", None, "ТОК", "Сравните токи в ветвях"),
    ("end", None, "", ""),
]
header = """[Script Info]
ScriptType: v4.00+
PlayResX: 1920
PlayResY: 1080
ScaledBorderAndShadow: yes
YCbCr Matrix: TV.709
[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: title,Segoe UI,60,&H00FAF7F1,&H00000000,&H00000000,&H00000000,0,0,0,0,100,100,0,0,1,0,0,7,0,0,0,1
[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
"""
mint = "C3E859"
white = "FAF7F1"
grey = "D9C6B3"

def event(t, text, delay=0, layer=1):
    return f"Dialogue: {layer},0:00:{t + delay:05.2f},0:00:{t+4:02}.00,title,,0,0,0,,{text}\n"

def line(t,x,y,size,words,color=white,bold=0,delay=0,align=7):
    return event(t,rf"{{\an{align}\move({x},{y+18},{x},{y},0,325)\fad(180,120)\fs{size}\b{bold}\1c&H{color}&}}{words}",delay)

def trace(t,x,y):
    return event(t,rf"{{\pos({x},{y})\fad(200,120)\p1\1c&H{mint}&}}m 0 42 l 54 42 74 82 109 0 129 42 197 42 197 49 125 49 109 17 74 99 50 49 0 49")

subs=header
args=[]
filters=[]
for i,(scene,box,kicker,words) in enumerate(shots):
    t=i*4
    if box:
        x,y,w,h,dx,dy,dw=box
        size="1280x720" if i in (2,3) else "1920x1080"
        args+=["-i",str(work/f"a16-{scene}"/f"voltspace-{size}.png")]
        # Supersample before moving the crop to reduce one-pixel jitter.
        k=2
        progress="(0.5-0.5*cos(PI*on/119))"
        effect=(f"scale=iw*{k}:ih*{k}:flags=bicubic,format=yuv444p,"
                f"zoompan=z='iw/({w}*{k}+({dw-w}*{k})*{progress})':"
                f"x='{x*k}+({dx-x}*{k})*{progress}':y='{y*k}+({dy-y}*{k})*{progress}':"
                "d=120:s=1920x896:fps=30,pad=1920:1080:0:0:0x10161d")
    elif scene=="end":
        args+=["-f","lavfi","-i","color=c=0x10161d:s=1920x1080:r=30:d=4"]
        effect="null"
    else:
        args+=["-framerate","30","-i",str(work/f"a16-{scene}"/"orbit-%03d.png")]
        if i==0:
            effect="crop=588:362:348:154,scale=1200:738:flags=lanczos,pad=1920:1080:695:166:0x16191d"
        else:
            effect="crop=736:414:256:104,scale=1592:896:flags=lanczos,pad=1920:1080:164:0:0x16191d,drawbox=y=896:h=184:w=iw:c=0x10161d:t=fill"
    filters.append(f"[{i}:v]{effect},setsar=1,format=yuv420p,trim=end_frame=120,setpts=PTS-STARTPTS[v{i}]")
    if kicker:
        subs+=line(t,84,914,29,f"0{i}    /    {kicker}",mint,700)
        subs+=line(t,82,957,55,words,white,600,0.07)
        subs+=line(t,1838,952,34,"VoltSpace",grey,600,0,9)
        subs+=event(t,rf"{{\move(-1920,1073,0,1073,0,3990)\p1\1c&H{mint}&}}m 0 0 l 1920 0 1920 7 0 7")
subs+=trace(0,92,286)
subs+=line(0,82,412,137,"VoltSpace",white,700,0.12)
subs+=line(0,91,590,51,"Электрические цепи",grey,400,0.28)
subs+=line(0,91,655,51,"в 2D и 3D",grey,400,0.35)
subs+=trace(28,862,216)
subs+=line(28,960,356,152,"VoltSpace",white,700,0.08,8)
subs+=line(28,960,557,54,"Бесплатно. Открытый код. Работает офлайн.",grey,400,0.2,8)
subs+=line(28,960,712,54,"github.com/denterion/VoltSpace",mint,600,0.34,8)
subs+=line(28,960,871,30,"WINDOWS x64     /     ALPHA 16",grey,600,0.45,8)
ass=work/"a16-titles.ass"
ass.write_text(subs,encoding="utf-8-sig")
filters.append("".join(f"[v{i}]" for i in range(len(shots)))+f"concat=n={len(shots)}:v=1:a=0,ass={ass.as_posix()},fade=in:d=0.25,fade=out:st=31.6:d=0.4[out]")
subprocess.run([ff,"-hide_banner","-loglevel","error","-y","-filter_complex_threads","3",*args,"-i",score,
                "-filter_complex",";".join(filters),"-map","[out]","-map","8:a","-af","afade=t=out:st=31.65:d=0.35",
                "-c:v","libx264","-threads","5","-preset","veryfast","-crf","16","-pix_fmt","yuv420p",
                "-c:a","aac","-b:a","192k","-movflags","+faststart","-t","32",str(out)],check=True)
