import sys,time
n=int(sys.argv[1]); b=bytearray(n)
for i in range(0,n,4096): b[i]=1
print(n,flush=True)
time.sleep(.2)
