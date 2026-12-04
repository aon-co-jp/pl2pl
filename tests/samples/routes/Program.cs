var app = WebApplication.Create();
app.MapPut("/todos/{id:int}", () => 1);
app.Run();
