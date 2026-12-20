// Constant expressions only. Keep exact fractions and bound intermediate work.
function formulaProgram(input){
  if(input.length>512)throw Error('式は512文字以内です。');
  const s=input.normalize('NFKC').replaceAll('×','*').replaceAll('÷','/').replaceAll('−','-');
  let pos=0;
  function take(token){
    while(/\s/.test(s[pos]||''))pos++;
    if(!s.startsWith(token,pos))return false;
    pos+=token.length;
    return true;
  }
  function fraction(n,d=1n){
    if(!d)throw Error('0 では割れません。');
    if(d<0n){n=-n;d=-d}
    let a=n<0n?-n:n,b=d;
    while(b)[a,b]=[b,a%b];
    n/=a;d/=a;
    if(n.toString().length>512||d.toString().length>512)throw Error('途中の値が大きすぎます。');
    return [n,d];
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
  if(n< -999999999n||n>999999999n||d>999999999n)throw Error('約分後の分子・分母は各9桁以内です。');
  // Move through zero so each literal fits even when n is negative.
  let source='x = 0\n'+(n<0n?'x -= '+(-n):'x += '+n)+'\nprint(x)\n';
  if(d!==1n)source+=(n<0n?'x += '+(-n):'x -= '+n)+'\nx += '+d+'\nprint(x)\n';
  return {source,result:d===1n?String(n):n+'/'+d};
}
if(typeof module!=='undefined')module.exports=formulaProgram;
