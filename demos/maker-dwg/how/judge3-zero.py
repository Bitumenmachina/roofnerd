import sys
p = sys.argv[1]; L = open(p).read().split('\n'); n = 0
for i in range(1, len(L)):
    if L[i].strip() == '7.25' and L[i-1].strip() in ('41', '42', '43'):
        L[i] = '0.0'; n += 1
open(p, 'w').write('\n'.join(L)); print(p.split('/')[-1], n)
