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
