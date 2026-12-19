import re,os,glob,sys
parts_dir,out=sys.argv[1],sys.argv[2]
n=0
for p in sorted(glob.glob(os.path.join(parts_dir,'PART_*.txt'))):
    data=open(p,encoding='utf-8',errors='replace').read()
    for m in re.finditer(r'========== FILE START ==========\nFILE PATH: (.*?)\nORIGINAL SIZE: (\d+) bytes\n========== FILE CONTENT START ==========\n(.*?)\n?========== FILE CONTENT END ==========',data,re.S):
        path=m.group(1).replace('openGym-main/','',1)
        fp=os.path.join(out,path); os.makedirs(os.path.dirname(fp),exist_ok=True)
        open(fp,'w',encoding='utf-8').write(m.group(3)); n+=1
print(n)
