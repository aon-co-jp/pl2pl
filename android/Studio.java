package jp.co.aon.pl2pl;
import android.app.*;
import android.content.*;
import android.net.Uri;
import android.os.Bundle;
import android.webkit.*;
import android.widget.Toast;
import java.io.*;
import java.nio.charset.StandardCharsets;

public class Studio extends Activity {
    WebView view;
    ValueCallback<Uri[]> picker;
    String pending;
    void note(String s){Toast.makeText(this,s,Toast.LENGTH_SHORT).show();}
    final class Files {
        @JavascriptInterface public void copy(String text){
            runOnUiThread(()->{
                ((ClipboardManager)getSystemService(CLIPBOARD_SERVICE)).setPrimaryClip(ClipData.newPlainText("pl2pl",text));
                note("Copied / コピーしました");
            });
        }
        @JavascriptInterface public void save(String name,String text){
            runOnUiThread(()->{
                if(pending!=null||!name.matches("[A-Za-z0-9_.-]{1,60}"))return;
                pending=text;
                try{startActivityForResult(new Intent(Intent.ACTION_CREATE_DOCUMENT)
                    .addCategory(Intent.CATEGORY_OPENABLE).setType("text/plain").putExtra(Intent.EXTRA_TITLE,name),2);}
                catch(ActivityNotFoundException e){pending=null;note("No file picker");}
            });
        }
    }
    @Override public void onCreate(Bundle state){
        super.onCreate(state);
        view=new WebView(this);
        setContentView(view);
        WebSettings settings=view.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setAllowFileAccess(false);settings.setAllowContentAccess(false);
        settings.setBlockNetworkLoads(true);
        view.addJavascriptInterface(new Files(),"LocalFile");
        view.setWebViewClient(new WebViewClient(){
            @Override public boolean shouldOverrideUrlLoading(WebView v,WebResourceRequest req){
                Uri u=req.getUrl();
                if("https".equals(u.getScheme())&&"github.com".equals(u.getHost())){
                    try{startActivity(new Intent(Intent.ACTION_VIEW,u));}catch(ActivityNotFoundException ex){note("No browser");}
                }
                return true;
            }
        });
        view.setWebChromeClient(new WebChromeClient(){
            @Override public boolean onShowFileChooser(WebView v,ValueCallback<Uri[]> cb,FileChooserParams params){
                if(picker!=null)picker.onReceiveValue(null);
                picker=cb;
                try{startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*").addCategory(Intent.CATEGORY_OPENABLE),1);}
                catch(ActivityNotFoundException ex){picker=null;cb.onReceiveValue(null);}
                return true;
            }
        });
        try(InputStream in=getAssets().open("pl2pl-studio.html")){
            ByteArrayOutputStream bytes=new ByteArrayOutputStream();
            byte[] buffer=new byte[8192];int n;
            while((n=in.read(buffer))!=-1)bytes.write(buffer,0,n);
            view.loadDataWithBaseURL("https://pl2pl.invalid/",bytes.toString("UTF-8"),"text/html","UTF-8",null);
        }catch(IOException e){note(e.getMessage());}
    }
    @Override protected void onActivityResult(int req,int res,Intent data){
        super.onActivityResult(req,res,data);
        Uri uri=res==RESULT_OK&&data!=null?data.getData():null;
        if(uri!=null&&!"content".equals(uri.getScheme()))uri=null;
        if(req==1&&picker!=null){picker.onReceiveValue(uri==null?null:new Uri[]{uri});picker=null;}
        if(req==2){
            String text=pending;pending=null;
            if(uri!=null&&text!=null){
                try(OutputStream out=getContentResolver().openOutputStream(uri,"wt")){
                    if(out==null)throw new IOException();
                    out.write(text.getBytes(StandardCharsets.UTF_8));note("Saved / 保存しました");
                }catch(IOException|SecurityException e){note("Save failed / 保存失敗");}
            }
        }
    }
    @Override protected void onDestroy(){view.destroy();super.onDestroy();}
}