"""Generate native NSIS resources using the same trace as the start page."""
import math
import struct


def pixel(x, y):
    points = [(0.08, .27), (.27, .27), (.46, .78), (.69, .19), (.82, .19)]
    for (a, b), (c, d) in zip(points, points[1:]):
        u, v = c-a, d-b
        t = min(1., max(0., ((x-a)*u+(y-b)*v)/(u*u+v*v)))
        if math.hypot(x-a-t*u, y-b-t*v) < .04:
            return True
    return (.63 < x < .88 and .52 < y < .60) or math.hypot(x-.86, y-.19) < .075


def installer_art(folder):
    icons = []
    sizes = [16, 32, 48, 64]
    header = struct.pack("<HHH", 0, 1, len(sizes))
    offset = 6+16*len(sizes)
    for n in sizes:
        image = bytearray(struct.pack("<IiiHHIIiiII", 40,n,2*n,1,32,0,4*n*n,0,0,0,0))
        for y in reversed(range(n)):
            for x in range(n):
                image.extend((191,229,67,255) if pixel((x+.5)/n,(y+.5)/n) else (32,24,17,255))
        image.extend(bytes(4*((n+31)//32)*n))
        header += struct.pack("<BBBBHHII",n,n,0,0,1,32,len(image),offset)
        offset += len(image)
        icons.append(image)
    (folder/"voltspace.ico").write_bytes(header+b"".join(icons))

    # 24-bit Windows DIB for the finish page. No web view or network assets.
    w, h = 164, 314
    bitmap = bytearray()
    for y in reversed(range(h)):
        for x in range(w):
            ink = (39,32,25)
            if x%16==2 and y%16==2:
                ink = (87,76,61)
            if pixel((x-18)/128,(y-38)/128):
                ink = (191,229,67)
            if abs(y-231-34*math.sin(x/12)*math.exp(-x/112)) < 1:
                ink = (254,183,94)
            bitmap.extend(ink)
    head = struct.pack("<2sIHHI",b"BM",54+len(bitmap),0,0,54)
    head += struct.pack("<IiiHHIIiiII",40,w,h,1,24,0,len(bitmap),0,0,0,0)
    (folder/"finish.bmp").write_bytes(head+bitmap)
