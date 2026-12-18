import sys, random
src, dst, seed = sys.argv[1], sys.argv[2], int(sys.argv[3])
b = bytearray(open(src,'rb').read()); r = random.Random(seed)
for _ in range(1):
    i = r.randrange(128, len(b)); b[i] ^= 1 << r.randrange(8)
open(dst,'wb').write(b); print(i)
