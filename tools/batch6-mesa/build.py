import json,shlex,subprocess,pathlib,sys
build,src,fixture,output=sys.argv[1:]
db=json.loads((pathlib.Path(build)/'compile_commands.json').read_text())
row=next(r for r in db if r['file'].endswith('/rb_tree.c'))
args=row.get('arguments') or shlex.split(row['command'])
def compile_to(source,out,extra):
    result=[];i=0
    while i<len(args):
        a=args[i];i+=1
        if a in ('-o','-MF','-MQ','-MT'):i+=1;continue
        if a in ('-c','-MD','-MMD','-MP') or a==row['file']:continue
        result.append(a)
    subprocess.run(result+['-DPR=217','-DNDEBUG','-O3','-ffunction-sections','-fdata-sections',*extra,'-c',source,'-o',out],cwd=row['directory'],check=True)
compile_to(str((pathlib.Path(src)/'src/util/rb_tree.c').resolve()),output+'.rb.o',[])
for mode in ('timing','census'):
    compile_to(fixture,output+'.'+mode+'.o',['-DCENSUS'] if mode=='census' else [])
    subprocess.run(['cc','-Wl,--gc-sections',output+'.rb.o',output+'.'+mode+'.o','-o',output+'.'+mode],check=True)
