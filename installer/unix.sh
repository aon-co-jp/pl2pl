#!/bin/sh
set -eu
PATH=/usr/xpg4/bin:/usr/bin:/bin:$PATH
export PATH
case "$1" in
install)
  dest=$HOME/.local/bin
  mkdir -p "$dest"
  if test -f "$dest/pl2pl-unix"; then echo "pl2pl-unix exists" >&2; exit 1; fi
  sh "$0" test
  (set -C; cat "$0" > "$dest/pl2pl-unix")
  chmod 755 "$dest/pl2pl-unix"
  echo "$dest/pl2pl-unix"
  ;;
test)
  for a in cobol c cpp fortran pascal php perl; do
    for b in spring spring-boot fastapi axum poem; do
      printf 'x = 5\nx += 37\nprint(x)\nx -= 50\nprint(x)\n' | sh "$0" convert python "$a" | sh "$0" convert "$a" "$b" > /dev/null
    done
  done
  echo "35/35 generation OK"
  ;;
convert)
  LC_ALL=C awk -v src="$2" -v dst="$3" '
@@GRAMMAR@@
function trim(s){sub(/^[ \t]+/,"",s);sub(/[ \t\r]+$/,"",s);return s}
function emit(s){if(s!="")print s}
function num(fmt,s,    m,k,n){
 m=index(fmt,"#"); k=length(s)-length(fmt)+1
 if(m==0||k<1||substr(s,1,m-1)!=substr(fmt,1,m-1)||substr(s,m+k)!=substr(fmt,m+1))return -1
 n=substr(s,m,k)
 if(n!~/^(0|[1-9][0-9]*)$/||length(n)>9)return -1
 return n+0
}
{ v=trim($0);if(v!="")L[++count]=v }
END{
 if(src!~/^(cobol|c|cpp|fortran|pascal|php|perl|python)$/||dst!~/^(cobol|c|cpp|fortran|pascal|php|perl|spring|spring-boot|fastapi|axum|poem|python)$/)exit 2
 first=1;last=count
 n=split(T[src,0],H,"\n");for(i=1;i<=n;i++)if(trim(H[i])!=""&&L[first++]!=trim(H[i]))exit 2
 n=split(T[src,5],H,"\n");for(i=n;i>=1;i--)if(trim(H[i])!=""&&L[last--]!=trim(H[i]))exit 2
 if(first>last)exit 2
 for(i=first;i<=last;i++){
  if(i==first){op=1;v=num(T[src,1],L[i]);if(v<0)exit 2;x=v}
  else if(L[i]==T[src,3])op=3
  else if((v=num(T[src,2],L[i]))>=0){op=2;x+=v}
  else if((v=num(T[src,4],L[i]))>=0){op=4;x-=v}
  else exit 2
  if(x>999999999||x< -999999999)exit 2
  s=T[dst,op];if(op!=3)sub(/#/,sprintf("%.0f",v),s);O[i]=s
 }
 emit(T[dst,0]);for(i=first;i<=last;i++)print O[i];emit(T[dst,5])
}' || { echo "Unsupported calculator syntax, target or range" >&2; exit 2; }
  ;;
*) echo "install | test | convert FROM TO < input" >&2;exit 2;;
esac
