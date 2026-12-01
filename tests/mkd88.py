# ベタイメージ(720KB: 80トラック×2面×9セクター×512)を D88 にする試験用の変換。セクター順はわざと逆に並べる。
import sys, struct
raw = open(sys.argv[1], 'rb').read(); out = sys.argv[2]
tracks = []
for t in range(160):
    secs = b''
    for r in reversed(range(1, 10)):
        data = raw[(t*9 + r-1)*512:(t*9 + r)*512]
        secs += struct.pack('<BBBBHBBB5sH', t//2, t%2, r, 2, 9, 0, 0, 0, b'\0'*5, 512) + data
    tracks.append(secs)
hdr_len = 0x2B0; offs = []; pos = hdr_len
for s in tracks: offs.append(pos); pos += len(s)
hdr = b'TEST'.ljust(17, b'\0') + b'\0'*9 + b'\0' + b'\0' + struct.pack('<I', pos) + b''.join(struct.pack('<I', o) for o in offs) + b'\0'*4*(164-len(offs))
open(out, 'wb').write(hdr + b''.join(tracks))
