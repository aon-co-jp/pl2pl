function fraction(n,d=1n){
  if(!d)throw Error('0 では割れません。');
  if(d<0n){n=-n;d=-d}
  let a=n<0n?-n:n,b=d;
  while(b)[a,b]=[b,a%b];
  n/=a;d/=a;
  if(n.toString().length>512||d.toString().length>512)throw Error('途中の値が大きすぎます。');
  return [n,d];
}

// Constant expressions only. Keep exact fractions and bound intermediate work.
function rationalValue(input,trace=()=>{}){
  if(input.length>512)throw Error('式は512文字以内です。');
  const s=input.normalize('NFKC').replaceAll('×','*').replaceAll('÷','/').replaceAll('−','-');
  let pos=0;
  function take(token){
    while(/\s/.test(s[pos]||''))pos++;
    if(!s.startsWith(token,pos))return false;
    pos+=token.length;
    return true;
  }
  function atom(){
    const abs=take('abs');
    if(take('(')){
      const [n,d]=sum();
      if(!take(')'))throw Error('閉じ括弧が必要です。');
      if(abs)trace('abs');
      return [abs&&n<0n?-n:n,d];
    }
    const m=/^(?:\d+(?:\.\d*)?|\.\d+)/.exec(s.slice(pos));
    if(abs||!m)throw Error((pos+1)+'文字目に数値または括弧が必要です。');
    pos+=m[0].length;
    const [whole,part='']=m[0].split('.');
    const value=fraction(BigInt(whole+part),10n**BigInt(part.length));
    trace('number',...value);
    return value;
  }
  function unary(){
    if(take('+'))return unary();
    if(take('-')){const [n,d]=unary();trace('neg');return [-n,d]}
    const [n,d]=atom();
    if(!take('^')&&!take('**'))return [n,d];
    const [e,q]=unary();
    if(q!==1n||e< -32n||e>32n)throw Error('指数は −32 から 32 の整数です。');
    if(!n&&!e)throw Error('0 の 0 乗は扱えません。');
    trace('**',e);
    return e<0n?fraction(d**(-e),n**(-e)):fraction(n**e,d**e);
  }
  function product(){
    let [a,b]=unary();
    for(;;){
      const mul=take('*');
      if(!mul&&!take('/'))return [a,b];
      const [c,d]=unary();
      trace(mul?'*':'/');
      [a,b]=mul?fraction(a*c,b*d):fraction(a*d,b*c);
    }
  }
  function sum(){
    let [a,b]=product();
    for(;;){
      const plus=take('+');
      if(!plus&&!take('-'))return [a,b];
      const [c,d]=product();
      trace(plus?'+':'-');
      [a,b]=fraction(a*d+(plus?c:-c)*b,b*d);
    }
  }
  const [n,d]=sum();
  if(pos!==s.length)throw Error((pos+1)+'文字目から式を確認してください。');
  return [n,d];
}
function formulaProgram(input){
  const [n,d]=rationalValue(input);
  if(n< -999999999n||n>999999999n||d>999999999n)throw Error('約分後の分子・分母は各9桁以内です。');
  // Move through zero so each literal fits even when n is negative.
  let source='x = 0\n'+(n<0n?'x -= '+(-n):'x += '+n)+'\nprint(x)\n';
  if(d!==1n)source+=(n<0n?'x += '+(-n):'x -= '+n)+'\nx += '+d+'\nprint(x)\n';
  return {source,result:d===1n?String(n):n+'/'+d};
}
if(typeof module!=='undefined')module.exports=formulaProgram;

// Lists use increasing powers, so a constant and a vector share one input format.
function advancedMath(mode,first,second){
  function parseList(text){
    const parts=text.split(',');
    if(parts.length>16)throw Error('入力は16項までです。');
    return parts.map(x=>rationalValue(x));
  }
  const a=parseList(first);
  const mul=([n,d],[m,q])=>fraction(n*m,d*q);
  const add=([n,d],[m,q])=>fraction(n*q+m*d,d*q);
  const sub=(x,[n,d])=>add(x,[-n,d]);
  function show([n,d]){return d===1n?String(n):n+'/'+d}
  function polynomial(values){
    const terms=[];
    values.forEach(([n,d],i)=>{
      if(!n)return;
      const k=show([n<0n?-n:n,d]);
      const term=i===0?k:(k==='1'?'':k+'*')+(i===1?'x':'x^'+i);
      terms.unshift((n<0n?'-':'+')+term);
    });
    return terms.join('').replace(/^\+/,'')||'0';
  }
  if(mode==='diff')return polynomial(a.slice(1).map((v,i)=>mul(v,[BigInt(i+1),1n])));
  const primitive=[[0n,1n],...a.map((v,i)=>mul(v,[1n,BigInt(i+1)]))];
  if(mode==='primitive'){
    const p=polynomial(primitive);
    return p==='0'?'C':p+' + C';
  }
  const b=parseList(second);
  if(mode==='integral'){
    if(b.length!==2)throw Error('下限と上限を指定してください。');
    const at=x=>primitive.reduceRight((acc,v)=>add(mul(acc,x),v),[0n,1n]);
    return show(sub(at(b[1]),at(b[0])));
  }
  if(a.length!==b.length)throw Error('ベクトルの次元を合わせてください。');
  if(mode==='dot')return show(a.map((v,i)=>mul(v,b[i])).reduce(add));
  let result;
  if(mode==='cross'){
    if(a.length!==3)throw Error('外積には3次元ベクトルが必要です。');
    result=[0,1,2].map(i=>{
      const j=(i+1)%3,k=(i+2)%3;
      return sub(mul(a[j],b[k]),mul(a[k],b[j]));
    });
  }else if(mode==='add'||mode==='subtract'){
    result=a.map((v,i)=>mode==='add'?add(v,b[i]):sub(v,b[i]));
  }else throw Error('演算を選択してください。');
  return '['+result.map(show).join(', ')+']';
}
if(typeof module!=='undefined')module.exports.advancedMath=advancedMath;

// Emit only validated numeric constants and fixed Fortran statements.
function fortranMath(mode,first,second=''){
  const lines=['program calculation','  use iso_fortran_env, only: real64','  implicit none'];
  const emit=s=>lines.push('  '+s);
  function literal(n){
    const digits=n.toString();
    if(digits.length>100)throw Error('Fortran の数値は符号を含め100桁以内です。');
    return digits+'.0_real64';
  }
  function load(name,text){
    const [n,d]=rationalValue(text);
    emit(name+' = '+literal(n));
    if(d!==1n)emit(name+' = '+name+' / '+literal(d));
  }
  if(mode==='formula'){
    const ops=[];
    rationalValue(first,(...args)=>ops.push(args));
    emit('real(real64) :: t('+ops.length+')');

    let top=0;
    for(const [op,n,d] of ops){
      if(op==='number'){
        const dest='t('+(++top)+')';
        emit(dest+' = '+literal(n));
        if(d!==1n)emit(dest+' = '+dest+' / '+literal(d));
      }else if(op==='abs'||op==='neg'){
        const x='t('+top+')';
        emit(x+' = '+(op==='abs'?'abs('+x+')':'-'+x));
      }else{
        const y='t('+(top--)+')',x='t('+top+')';
        emit(x+' = '+x+' '+op+' '+(op==='**'?'('+n+')':y));
      }
    }
    emit('print *, t(1)');
  }else{
    advancedMath(mode,first,second);
    const a=first.split(','),b=second.split(','),size=a.length;
    const polynomial=['diff','primitive','integral'].includes(mode);
    emit('real(real64) :: a('+size+')');
    if(polynomial&&(mode!=='diff'||size>1))emit('integer :: i');
    if(mode==='integral')emit('real(real64) :: lo, hi, total');
    if(!polynomial)emit('real(real64) :: b('+size+')');
    a.forEach((v,i)=>load('a('+(i+1)+')',v));
    if(!polynomial)b.forEach((v,i)=>load('b('+(i+1)+')',v));
    if(mode==='integral'){
      load('lo',b[0]);load('hi',b[1]);
      emit('total = 0.0_real64');
      emit('do i = 1, size(a)');
      emit('  total = total + a(i) * (hi**i - lo**i) / i');
      emit('end do');
      emit('print *, total');
    }else if(mode==='diff'||mode==='primitive'){
      emit('! Output coefficients in ascending order. Integration constant = 0.');
      if(mode==='primitive'||size===1)emit('print *, 0.0_real64');
      if(mode==='primitive'||size>1){
        emit('do i = '+(mode==='diff'?2:1)+', size(a)');
        emit('  print *, a(i) '+(mode==='diff'?'* (i-1)':'/ i'));
        emit('end do');
      }
    }else{
      emit('print *, '+({add:'a + b',subtract:'a - b',dot:'dot_product(a,b)',
        cross:'cshift(a,1)*cshift(b,2) - cshift(a,2)*cshift(b,1)'})[mode]);
    }
  }
  return [...lines,'end program calculation',''].join('\n');
}
if(typeof module!=='undefined')module.exports.fortranMath=fortranMath;

// Each cell is a floating point temporary. Only parser tokens reach the emitter.
function numericProgram(lang,mode,first,second=''){
  if(lang==='fortran')return fortranMath(mode,first,second);
  const targets={
    python:['t = [0.0]*N','','abs','print(@)'],
    rust:['fn main(){\nlet mut t=[0.0_f64;N];','}','(@).abs()','println!("{}", @);'],
    c:['#include <stdio.h>\n#include <math.h>\nint main(void){\ndouble t[N];','return 0;\n}','fabs','printf("%.17g\\n", @);'],
    cpp:['#include <cstdio>\n#include <cmath>\nint main(){\ndouble t[N];','}','std::abs','std::printf("%.17g\\n", @);'],
    java:['class Main { public static void main(String[] args){\ndouble[] t=new double[N];','}}','Math.abs','System.out.println(@);'],
    csharp:['class Program { static void Main(){\ndouble[] t=new double[N];','}}','System.Math.Abs','System.Console.WriteLine(@);'],
    javascript:['const t = Array(N);','','Math.abs','console.log(@);'],
    typescript:['const t = Array<number>(N);','','Math.abs','console.log(@);'],
    go:['package main\nimport "fmt"\nfunc main(){\nvar t [N]float64','}','go','fmt.Println(@)'],
    ruby:['t=Array.new(N)','','(@).abs','puts @'],
    php:['<?php\n$t = array_fill(0,N,0.0);','','abs','echo @, PHP_EOL;'],
    perl:['my @t = (0.0) x N;','','abs','print @, "\\n";'],
    kotlin:['fun main(){\nval t=DoubleArray(N)','}','kotlin.math.abs','println(@)'],
    swift:['var t=Array(repeating: 0.0, count: N)','','abs','print(@)'],
    dart:['void main(){\nfinal t=List<double>.filled(N,0.0);','}','(@).abs()','print(@);']
  };
  const extra=expressionEmitter(lang);
  const spec=targets[lang]||extra;
  if(!spec)return null;
  const [header,footer,abs,output]=extra?[]:spec;
  const statements=[];
  let capacity=0;
  function emit(expr){
    if(extra)return extra.emit(expr);
    let top=0;
    const cell=i=>(['perl','php'].includes(lang)?'$':'')+'t['+i+']';
    const set=(x,v)=>statements.push(x+' = '+v+';');
    rationalValue(expr,(op,n,d)=>{
      if(op==='number'){
        if(String(n).length>100||String(d).length>100)throw Error('数値は100桁以内です。');
        set(cell(top++),n+'.0 / '+d+'.0');
        capacity=Math.max(capacity,top);
      }else if(op==='neg'||op==='abs'){
        const x=cell(top-1);
        if(op==='neg')set(x,'-'+x);
        else if(abs==='go')statements.push('if '+x+' < 0 { '+x+' = -'+x+' }');
        else set(x,abs.includes('@')?abs.replace('@',x):abs+'('+x+')');
      }else{
        const y=cell(--top),x=cell(top-1);
        if(op==='**'){
          set(y,x);
          set(x,'1.0');
          for(let i=0;i<Math.abs(Number(n));i++)set(x,x+(n<0n?' / ':' * ')+y);
        }else set(x,x+' '+op+' '+y);
      }
    });
    statements.push(output.replace('@',cell(0)));
  }
  if(mode==='formula')emit(first);
  else{
    advancedMath(mode,first,second);
    const list=s=>s.split(',').map(v=>{
      const [n,d]=rationalValue(v);
      return '('+n+'/'+d+')';
    });
    const a=list(first);
    if(mode==='diff'){
      if(a.length===1)emit('0');
      a.slice(1).forEach((v,i)=>emit(v+'*'+(i+1)));
    }else if(mode==='primitive'){
      emit('0');
      a.forEach((v,i)=>emit(v+'/'+(i+1)));
    }else{
      const b=list(second);
      if(mode==='integral')emit(a.map((v,i)=>v+'*('+b[1]+'^'+(i+1)+'-'+b[0]+'^'+(i+1)+')/'+(i+1)).join('+'));
      if(mode==='dot')emit(a.map((v,i)=>v+'*'+b[i]).join('+'));
      if(mode==='add'||mode==='subtract')a.forEach((v,i)=>emit(v+(mode==='add'?'+':'-')+b[i]));
      if(mode==='cross')for(let i=0;i<3;i++){
        const j=(i+1)%3,k=(i+2)%3;
        emit(a[j]+'*'+b[k]+'-'+a[k]+'*'+b[j]);
      }
    }
  }
  if(extra)return extra.finish();
  return [header.replace(/\bN\b/g,String(capacity)),...statements,footer,''].join('\n');
}
if(typeof module!=='undefined')module.exports.numericProgram=numericProgram;


// Immutable temporaries also fit expression-oriented languages.
function expressionEmitter(lang){
  const formats={
    fsharp:['','let # = @','printfn "%.15g" @'],
    vba:['Sub Main()','Dim # As Double\n# = @','Debug.Print @','End Sub'],
    elixir:['','# = @','IO.puts(@)'],
    lua:['','# = @','print(@)'],
    cobol:['>>SOURCE FORMAT FREE\nIDENTIFICATION DIVISION.\nPROGRAM-ID. CALC.\nDATA DIVISION.\nWORKING-STORAGE SECTION.','COMPUTE # = @.','DISPLAY @.','STOP RUN.'],
    bash:["#!/usr/bin/env bash\nawk 'BEGIN {",'# = @','printf "%.15g\\n", @',"}'"],
    awk:['BEGIN {','# = @','printf "%.15g\\n", @','}'],
    bc:['scale=25','# = @','@'],
    fish:['','set # (math -s 15 "@")','echo @'],
    scheme:['','(define # @)','(display @) (newline)'],
    racket:['#lang racket','(define # @)','(displayln @)'],
    ocaml:['','let # = @;;','Printf.printf "%.15g\\n" @;;'],
    forth:['','fvariable #\n@ # f!','@ f. cr','bye'],
    tcl:['','set # [expr {@}]','puts @'],
    raku:['','my $# = @;','say @;'],
    gleam:['import gleam/float\nimport gleam/io\npub fn main() {','  let # = @','  io.println(float.to_string(@))','}'],
    nim:['','let # = @','echo @'],
    crystal:['','# = @','puts @'],
    julia:['','# = @','println(@)'],
    scala:['object Main extends App {','val # = @','println(@)','}']
  };
  const spec=formats[lang];
  if(!spec)return null;
  const [header,assign,print,footer='']=spec,lines=[],decl=[];
  const ref=id=>['fish','tcl','raku'].includes(lang)?'$'+id:lang==='forth'?id+' f@':id;
  let count=0;
  function bind(value){
    const id='t'+(++count);
    if(lang==='cobol')decl.push('01 '+id+' USAGE COMP-2.');
    lines.push(assign.replaceAll('#',id).replace('@',()=>value));
    return ref(id);
  }
  function binary(x,op,y){
    if(['racket','scheme'].includes(lang))return '('+op+' '+x+' '+y+')';
    if(lang==='forth')return x+' '+y+' f'+op;
    return x+' '+op+(['gleam','ocaml'].includes(lang)?'.':'')+' '+y;
  }
  const lit=n=>n+(lang==='forth'?'e0':'.0');
  function emit(expr){
    const stack=[];
    rationalValue(expr,(op,n,d)=>{
      if(op==='number'){
        if(String(n).length>100||String(d).length>100)throw Error('数値は100桁以内です。');
        stack.push(()=>bind(binary(lit(n),'/',lit(d))));
      }else if(op==='abs'||op==='neg'){
        const child=stack.pop();
        stack.push(()=>{
          const x=child();
          if(op==='neg')return bind(binary(lit(0),'-',x));
          if(lang==='bc'){
            const y=bind(x);
            lines.push('if ('+y+' < 0) '+y+' = -'+y);
            return y;
          }
          const select='('+x+' < 0 ? -'+x+' : '+x+')';
          return bind(({fsharp:'abs '+x,cobol:'FUNCTION ABS('+x+')',lua:'math.abs('+x+')',
            bash:select,awk:select,scheme:'(abs '+x+')',racket:'(abs '+x+')',ocaml:'abs_float '+x,
            forth:x+' fabs',raku:x+'.abs',gleam:'float.absolute_value('+x+')',crystal:x+'.abs',
            scala:'math.abs('+x+')'})[lang]||'abs('+x+')');
        });
      }else{
        const right=stack.pop(),left=stack.pop();
        stack.push(()=>{
          if(op!=='**')return bind(binary(left(),op,right()));
          let value=bind(lit(1));
          if(!n)return value;
          const base=left();
          for(let i=0;i<Math.abs(Number(n));i++)value=bind(binary(value,n<0n?'/':'*',base));
          return value;
        });
      }
    });
    const result=stack.pop()();
    lines.push(print.replace('@',()=>result));
  }
  return {emit,finish:()=>[header,...decl,...(lang==='cobol'?['PROCEDURE DIVISION.']:[]),...lines,footer,''].join('\n')};
}
