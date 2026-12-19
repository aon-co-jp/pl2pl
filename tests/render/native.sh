#!/usr/bin/env bash
set -eu
cache=${VIEW_CACHE:-$HOME/.cache/view19}
export PATH="$cache/elixir/bin:$PATH" HEX_CACERTS_PATH=/etc/ssl/certs/ca-certificates.crt
export VIEW_CACHE="$cache"
php <<'PHP'
<?php
require getenv("VIEW_CACHE")."/vendor/autoload.php";
require "/usr/share/php/Twig/autoload.php";
$title=file_get_contents('title');
$twig=new Twig\Environment(new Twig\Loader\ArrayLoader(['a'=>file_get_contents('templates/twig')]));
file_put_contents('output/twig',$twig->render('a',compact('title')));
$b=new Illuminate\View\Compilers\BladeCompiler(new Illuminate\Filesystem\Filesystem(),sys_get_temp_dir());
ob_start();
eval('?>'.$b->compileString(file_get_contents('templates/blade')));
file_put_contents('output/blade',ob_get_clean());
PHP
ruby <<'RB'
require 'logger'
require 'action_view'
require 'haml'
require 'slim'
title=File.read('title')
File.write('output/erb',ERB.new(File.read('templates/erb')).result(binding))
File.write('output/rails',ActionView::Base.with_empty_template_cache.empty.render(inline:File.read('templates/rails'),locals:{title:title}))
File.write('output/haml',Haml::Template.new{File.read('templates/haml')}.render(Object.new,title:title))
File.write('output/slim',Slim::Template.new{File.read('templates/slim')}.render(Object.new,title:title))
RB
perl -MMojolicious -MMojo::File=path -MEncode -e '
my $app=Mojolicious->new; my $c=$app->build_controller;
$c->stash(title=>decode_utf8(path("title")->slurp));
print encode_utf8($c->render_to_string(inline=>path("templates/mojolicious")->slurp,handler=>"ep"));
' >output/mojolicious
cat >main.go <<'GO'
package main
import("html/template";"os")
func main(){t,_:=os.ReadFile("title");if err:=template.Must(template.ParseFiles("templates/go-html-template")).Execute(os.Stdout,map[string]string{"Title":string(t)});err!=nil{panic(err)}}
GO
GO111MODULE=off GOTOOLCHAIN=local go run main.go >output/go-html-template
cat >Heading.java <<'JAVA'
import java.nio.file.*;
import org.thymeleaf.*;
import org.thymeleaf.context.Context;
import org.thymeleaf.templateresolver.StringTemplateResolver;
class Heading {public static void main(String[] args)throws Exception{
TemplateEngine t=new TemplateEngine(); t.setTemplateResolver(new StringTemplateResolver());
Context c=new Context(); c.setVariable("title",Files.readString(Path.of("title")));
System.out.print(t.process(Files.readString(Path.of("templates/thymeleaf")),c));}}
JAVA
java -cp "$(cat "$cache/cp")" Heading.java >output/thymeleaf
mkdir -p "$cache/ask/templates"
cp templates/askama "$cache/ask/templates/heading.html"
cat >"$cache/ask/src/main.rs" <<'RS'
use askama::Template;
#[derive(Template)]
#[template(path="heading.html")]
struct Heading{title:String}
fn main(){print!("{}",Heading{title:std::fs::read_to_string("title").unwrap()}.render().unwrap())}
RS
cargo run --quiet --manifest-path "$cache/ask/Cargo.toml" >output/askama
cat "$cache/mix.exs" > heading.exs
cat >>heading.exs <<'EX'
defmodule Heading do
  use Phoenix.Component
  def render(assigns) do
    ~H"""
EX
printf '    ' >>heading.exs
cat templates/heex >>heading.exs
printf '\n    """\n  end\nend\n' >>heading.exs
echo 'File.write!("output/heex", Phoenix.HTML.Safe.to_iodata(Heading.render(%{title: File.read!("title")})))' >>heading.exs
elixir heading.exs
