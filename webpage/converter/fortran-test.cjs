const {fortranMath}=require('./formula.js');
const {execFileSync}=require('node:child_process');
const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');

const cases=[
  ['formula','(1.5 + 1/3) × 2^2','',[22/3]],
  ['formula','abs(-3/4) ÷ .5','',[1.5]],
  ['formula','(-2)^-3','',[-0.125]],
  ['formula','2**3**2-1','',[511]],
  ['formula','0.1+0.2','',[0.3]],
  ['diff','1,2,3','',[2,6]],['diff','1','',[0]],
  ['primitive','1,2,3','',[0,1,1,1]],
  ['integral','1,2,3','0,1',[3]],['integral','0,0,1','1,0',[-1/3]],
  ['add','1,2,3','4,5,6',[5,7,9]],['subtract','1,2,3','4,5,6',[-3,-3,-3]],
  ['dot','1,2,3','4,5,6',[32]],['cross','1,2,3','4,5,6',[-3,6,-3]]
];
module.exports=cases;
if(require.main===module){
const cwd=fs.mkdtempSync(path.join(require('node:os').tmpdir(),'pl2pl-formula-'));
try{
  for(const [mode,a,b,want] of cases){
    fs.writeFileSync(path.join(cwd,'calc.f90'),fortranMath(mode,a,b));
    execFileSync('gfortran',['-std=f2008','-Wall','-Werror','-fcheck=all','calc.f90','-o','calc'],{cwd});
    const actual=execFileSync('./calc',[],{cwd,encoding:'utf8'}).trim().split(/\s+/).map(Number);
    assert.equal(actual.length,want.length);
    want.forEach((x,i)=>assert(Math.abs(x-actual[i])<1e-12,mode+' '+a+' '+actual));
  }
  console.log(cases.length,'Fortran programs compiled and passed');
}finally{
  for(const file of ['calc.f90','calc'])fs.rmSync(path.join(cwd,file),{force:true});
  fs.rmdirSync(cwd);
}
}
