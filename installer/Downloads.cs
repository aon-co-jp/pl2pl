using System;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Drawing;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using System.Windows.Forms;
using System.Web.Script.Serialization;

class Downloads : Form {
    static readonly string[] Topics = "ecommerce web mobile blog portfolio booking education game business developer-tools calendar chat".Split(' ');
    static readonly string[][] Words = ReadWords();
    static string[][] ReadWords() {
        using (var reader = new StreamReader(typeof(Downloads).Assembly.GetManifestResourceStream("categories"), Encoding.UTF8)) {
            return reader.ReadToEnd().Split(new[]{'\n','\r'},StringSplitOptions.RemoveEmptyEntries).Select(x=>x.Split('|')).ToArray();
        }
    }
    static int Language(string culture) {
        string code=culture.Split('-')[0].ToLowerInvariant();
        if(code=="zh")code=Regex.IsMatch(culture,"TW|HK|MO|Hant",RegexOptions.IgnoreCase)?"zh-TW":"zh-CN";
        int index=Array.FindIndex(Words,row=>row[0]==code);
        return index<0?1:index;
    }
    static string Category(int lang,int category) {
        string primary=Words[lang][2+category], en=Words[1][2+category];
        return en+"（"+primary+"）";
    }
    static ComboBox Choice(){return new ComboBox{DropDownStyle=ComboBoxStyle.DropDownList,IntegralHeight=false,DropDownHeight=290};}
    ComboBox language=Choice(),category=Choice(),mode=Choice(),repos=Choice();
    TextBox parent=new TextBox(), custom=new TextBox(), repo=new TextBox(), keywords=new TextBox();
    TextBox preview=new TextBox{ReadOnly=true,Multiline=true,BackColor=Color.AliceBlue,BorderStyle=BorderStyle.FixedSingle};
    Label status=new Label{AutoEllipsis=true,ForeColor=Color.MidnightBlue};
    Button search=new Button{Text="星順に検索 / Search"},browse=new Button{Text="参照 / Browse"},download=new Button{Text="ダウンロード / Download"},history=new Button{Text="DL済み / History"};
    bool translating;
    string[] names=new string[0];
    string Project {get {return mode.SelectedIndex==1 ? category.Text : mode.SelectedIndex==2 ? custom.Text.Trim():"";}}
    static string RepoName(string value){
        string name=value.Trim().TrimEnd('/').Split('/').Last();
        return name.EndsWith(".git",StringComparison.Ordinal)?name.Substring(0,name.Length-4):name;
    }
    void Row(int y,string title,Control c,Control right=null) {
        var l=new Label{Text=title,TextAlign=ContentAlignment.MiddleLeft};
        l.SetBounds(22,y,206,31); Controls.Add(l);
        c.SetBounds(230,y,right==null?496:325,32);Controls.Add(c);
        if(right!=null){right.SetBounds(562,y-2,164,33);Controls.Add(right);}
    }
    public Downloads(){
        Font=new Font("Yu Gothic UI",10);
        AutoScaleMode=AutoScaleMode.Dpi;
        Text="pl2pl   |   GitHub ダウンロード"; BackColor=Color.White;
        ClientSize=new Size(750,596);FormBorderStyle=FormBorderStyle.FixedDialog;
        MaximizeBox=false;StartPosition=FormStartPosition.CenterScreen;AutoScroll=true;
        var heading=new Label{Text="GitHub   /   保存先を選択    Select destination",Font=new Font(Font.FontFamily,15,FontStyle.Bold),ForeColor=Color.FromArgb(26,63,101)};
        heading.SetBounds(22,16,705,40); Controls.Add(heading);
        Row(66,"表示言語 / Language",language);
        Row(107,"カテゴリ / Category",category);
        Row(148,"検索語 / Keywords",keywords,search);
        Row(189,"星順 / Most stars",repos);
        Row(230,"GitHub URL / owner/repo",repo);
        Row(285,"親フォルダ / Parent",parent,browse);
        Row(326,"プロジェクト / Project",mode);
        Row(367,"自由入力 / Custom name",custom);
        Row(411,"保存先 / Destination",preview);preview.Height=60;
        status.SetBounds(22,478,705,50);Controls.Add(status);
        history.SetBounds(22,538,184,40); Controls.Add(history);
        download.SetBounds(470,538,255,40);download.FlatStyle=FlatStyle.Flat;
        download.ForeColor=Color.White;download.BackColor=Color.FromArgb(22,94,161);Controls.Add(download);
        parent.Text=Environment.GetFolderPath(Environment.SpecialFolder.MyDocuments);
        mode.Items.AddRange(new object[]{"作成しない / No project folder","カテゴリ名を使う / Use category","自由入力 / Custom name"});
        mode.SelectedIndex=0;
        language.Items.Add("自動 / Auto · "+Words[Language(CultureInfo.CurrentUICulture.Name)][1]);
        foreach(var row in Words)language.Items.Add(row[1]);
        language.SelectedIndexChanged+=delegate{
            int lang=language.SelectedIndex==0?Language(CultureInfo.CurrentUICulture.Name):language.SelectedIndex-1;
            int old=Math.Max(0,category.SelectedIndex);
            translating=true; category.Items.Clear();
            for(int i=0;i<Topics.Length;i++)category.Items.Add(Category(lang,i));
            category.SelectedIndex=old; translating=false;
            RefreshPath();
        };
        language.SelectedIndex=0;
        category.SelectedIndexChanged+=delegate{if(translating)return; repos.Items.Clear();names=new string[0];RefreshPath();};
        repos.SelectedIndexChanged+=delegate{if(repos.SelectedIndex>=0)repo.Text=names[repos.SelectedIndex];};
        browse.Click+=delegate{using(var dlg=new FolderBrowserDialog{SelectedPath=parent.Text,Description="pl2pl の親フォルダ / Parent folder"}){if(dlg.ShowDialog(this)==DialogResult.OK)parent.Text=dlg.SelectedPath;}};
        foreach(var box in new[]{parent,custom,repo})box.TextChanged+=delegate{RefreshPath();};
        mode.SelectedIndexChanged+=delegate{RefreshPath();};
        search.Click+=async delegate{await Busy(Search);};
        download.Click+=async delegate{await Busy(Download);};
        history.Click+=async delegate{await Busy(History);};
        status.Text="GitHub URL を直接入力、または GitHub CLI で検索 / Paste a URL or search with gh";
        RefreshPath();
    }
    void RefreshPath(){
        custom.Enabled=mode.SelectedIndex==2;
        string p=parent.Text.Trim().TrimEnd('\\','/');
        if(!String.Equals(p.Split('\\','/').Last(),"pl2pl",StringComparison.OrdinalIgnoreCase))p+="\\pl2pl";
        preview.Text=p+"\\"+(Project.Length==0?"":Project+"\\")+(RepoName(repo.Text).Length==0?"<repository>":RepoName(repo.Text))+"\\";
        download.Enabled=repo.Text.Trim().Length>0&&parent.Text.Trim().Length>0;
    }
    static string Quote(string s){
        if(s.IndexOfAny(new[]{'"','\r','\n','\0'})>=0)throw new ArgumentException("Invalid characters / 入力を確認してください");
        return "\""+s+new string('\\',s.Length-s.TrimEnd('\\').Length)+"\"";
    }
    static async Task<string> Cli(params string[] args){
        var start=new ProcessStartInfo(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"pl2pl.exe"),"github "+String.Join(" ",args.Select(Quote))){
            UseShellExecute=false,CreateNoWindow=true,RedirectStandardOutput=true,RedirectStandardError=true,
            StandardOutputEncoding=Encoding.UTF8,StandardErrorEncoding=Encoding.UTF8};
        using(var proc=Process.Start(start)){
            var o=proc.StandardOutput.ReadToEndAsync();var e=proc.StandardError.ReadToEndAsync();
            await Task.WhenAll(o,e);proc.WaitForExit();
            if(proc.ExitCode!=0)throw new Exception(e.Result);
            return o.Result.Trim();
        }
    }
    async Task Busy(Func<Task> work){
        Enabled=false;UseWaitCursor=true;status.Text="処理中 / Working…";
        try{await work();}
        catch(Exception e){status.Text="エラー / Error";MessageBox.Show(e.Message,"pl2pl",MessageBoxButtons.OK,MessageBoxIcon.Warning);}
        finally{UseWaitCursor=false;Enabled=true;}
    }
    public class Item {public string nameWithOwner{get;set;} public int stargazerCount{get;set;} public string repository{get;set;} public string directory{get;set;} public bool present{get;set;} public string local_path{get;set;} public string guide_path{get;set;}}
    public class Catalog {public Item[] items{get;set;}}
    async Task Search(){
        string dir=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"pl2pl","Search");
        Directory.CreateDirectory(dir);
        string file=Path.Combine(dir,Guid.NewGuid().ToString("N")+".json");
        await Cli("search",Topics[category.SelectedIndex],file,keywords.Text.Trim());
        var result=new JavaScriptSerializer().Deserialize<Catalog>(File.ReadAllText(file));
        repos.Items.Clear(); names=result.items.Select(i=>i.nameWithOwner).ToArray();
        foreach(var i in result.items)repos.Items.Add("★ "+i.stargazerCount+"   "+i.nameWithOwner);
        if(names.Length>0)repos.SelectedIndex=0;
        status.Text=names.Length+" 件 / repositories";
    }
    async Task Download(){
        string path=await Cli("download",repo.Text.Trim(),parent.Text.Trim(),Project);
        status.Text="保存完了 / Saved     "+path;
        if(Directory.Exists(path))Process.Start("explorer.exe",Quote(path));
    }
    async Task History(){
        var rows=new JavaScriptSerializer().Deserialize<Item[]>(await Cli("folders",parent.Text.Trim()));
        using(var list=new Form{Text="DL済み / Downloads",Size=new Size(800,465),StartPosition=FormStartPosition.CenterScreen,Font=Font}){
            var box=new ListBox{Dock=DockStyle.Fill,HorizontalScrollbar=true};
            foreach(var x in rows)box.Items.Add((x.present?"✓ ":"? ")+x.repository+"   "+x.local_path);
            var bar=new FlowLayoutPanel{Dock=DockStyle.Bottom,Height=54};
            var copy=new Button{Text="パスをコピー / Copy path",Width=207,Height=40};
            var guide=new Button{Text="Claude / Codex 用メモ",Width=190,Height=40};
            var open=new Button{Text="フォルダ / Open",Width=166,Height=40};
            Action update=delegate{
                int k=box.SelectedIndex;
                copy.Enabled=k>=0;
                open.Enabled=k>=0&&Directory.Exists(rows[k].local_path);
                guide.Enabled=k>=0&&File.Exists(rows[k].guide_path);
            };
            box.SelectedIndexChanged+=delegate{update();};
            copy.Click+=delegate{Clipboard.SetText(rows[box.SelectedIndex].local_path);};
            guide.Click+=delegate{
                string path=rows[box.SelectedIndex].guide_path;
                if(path.EndsWith(".md",StringComparison.OrdinalIgnoreCase))
                    Process.Start(Path.Combine(Environment.SystemDirectory,"notepad.exe"),Quote(path));
            };
            open.Click+=delegate{Process.Start("explorer.exe",Quote(rows[box.SelectedIndex].local_path));};
            bar.Controls.AddRange(new Control[]{copy,guide,open});
            list.Controls.Add(box);list.Controls.Add(bar);
            if(rows.Length>0)box.SelectedIndex=0;
            else list.Text="DL済み / Downloads (0)";
            update();list.ShowDialog();
        }
        status.Text=rows.Length+" 件 / downloads";
    }
    [STAThread] static int Main(string[] args){
        Application.EnableVisualStyles();
        if(args.Length==1&&args[0]=="--test"){
            if(Quote(@"F:\")!="\"F:\\\\\"")return 6;
            if(Category(0,0)!="E-commerce（通販サイト）"||Category(1,0)!="E-commerce（E-commerce）"||Category(5,0)!="E-commerce（Onlinehandel）")return 5;
            if(Words.Length!=30||Words.Any(r=>r.Length!=14||r.Any(String.IsNullOrWhiteSpace))||Language("zh-HK")!=3||Language("ja-JP")!=0)return 1;
            using(var ui=new Downloads()){
                ui.parent.Text=@"F:\";ui.repo.Text="https://github.com/clementwzk/OpenCalc.git";
                if(ui.preview.Text!=@"F:\pl2pl\OpenCalc\")return 2;
                ui.mode.SelectedIndex=1;
                for(int i=1;i<=30;i++){ui.language.SelectedIndex=i;for(int j=0;j<Topics.Length;j++){ui.category.SelectedIndex=j;string pair=Category(i-1,j);if(pair!=Words[1][j+2]+"（"+Words[i-1][j+2]+"）"||pair.IndexOfAny(Path.GetInvalidFileNameChars())>=0||!ui.preview.Text.Contains(pair+"\\OpenCalc\\"))return 3;}}
                ui.mode.SelectedIndex=2;ui.custom.Text="通販サイト";ui.language.SelectedIndex=2;
                if(ui.preview.Text!=@"F:\pl2pl\通販サイト\OpenCalc\")return 4;
            }
            return 0;
        }
        Application.Run(new Downloads());return 0;
    }
}