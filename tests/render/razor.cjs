const fs=require('fs'),cp=require('child_process')
fs.mkdirSync('razor',{recursive:true})
fs.writeFileSync('razor/Check.csproj','<Project Sdk="Microsoft.NET.Sdk.Web"><PropertyGroup><TargetFramework>net10.0</TargetFramework><ImplicitUsings>enable</ImplicitUsings></PropertyGroup></Project>')
fs.writeFileSync('razor/Heading.razor',fs.readFileSync('templates/razor','utf8')+'\n@code { public record Data(string Title); private Data Model = new Data(File.ReadAllText("title")); }')
fs.writeFileSync('razor/Program.cs',`using Microsoft.AspNetCore.Components.Web;
using Check;
using var host = Host.CreateApplicationBuilder().Build();
var services = host.Services;
await using var renderer = new HtmlRenderer(services, services.GetRequiredService<ILoggerFactory>());
await renderer.Dispatcher.InvokeAsync(async () => {
    var result = await renderer.RenderComponentAsync<Heading>();
    File.WriteAllText("output/razor",result.ToHtmlString());
});`)
cp.execFileSync('dotnet',['build','razor/Check.csproj'],{stdio:'inherit'})
cp.execFileSync('dotnet',['razor/bin/Debug/net10.0/Check.dll'],{stdio:'inherit'})
