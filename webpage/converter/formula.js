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
function rationalValue(input){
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
      return [abs&&n<0n?-n:n,d];
    }
    const m=/^(?:\d+(?:\.\d*)?|\.\d+)/.exec(s.slice(pos));
    if(abs||!m)throw Error((pos+1)+'文字目に数値または括弧が必要です。');
    pos+=m[0].length;
    const [whole,part='']=m[0].split('.');
    return fraction(BigInt(whole+part),10n**BigInt(part.length));
  }
  function unary(){
    if(take('+'))return unary();
    if(take('-')){const [n,d]=unary();return [-n,d]}
    const [n,d]=atom();
    if(!take('^')&&!take('**'))return [n,d];
    const [e,q]=unary();
    if(q!==1n||e< -32n||e>32n)throw Error('指数は −32 から 32 の整数です。');
    if(!n&&!e)throw Error('0 の 0 乗は扱えません。');
    return e<0n?fraction(d**(-e),n**(-e)):fraction(n**e,d**e);
  }
  function product(){
    let [a,b]=unary();
    for(;;){
      const mul=take('*');
      if(!mul&&!take('/'))return [a,b];
      const [c,d]=unary();
      [a,b]=mul?fraction(a*c,b*d):fraction(a*d,b*c);
    }
  }
  function sum(){
    let [a,b]=product();
    for(;;){
      const plus=take('+');
      if(!plus&&!take('-'))return [a,b];
      const [c,d]=product();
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
