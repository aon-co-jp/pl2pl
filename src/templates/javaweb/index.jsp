<%@ page contentType="text/html;charset=UTF-8" pageEncoding="UTF-8" %>
<!doctype html>
<html lang="ja">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>COBOL programs</title>
  <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/bootstrap@5/dist/css/bootstrap.min.css">
  <link rel="stylesheet" href="${pageContext.request.contextPath}/css/style.css">
</head>
<body class="container py-4">
  <h1 class="h3">COBOL programs</h1>
  <div class="d-flex gap-2 flex-wrap" id="programs" data-base="${pageContext.request.contextPath}">
<% for (Object name : (java.util.List<?>) request.getAttribute("programs")) { /* names are [A-Za-z0-9_] */ %>
    <button type="button" class="btn btn-primary" data-program="<%= name %>"><%= name %></button>
<% } %>
  </div>
  <pre id="output" class="mt-3 p-3 bg-light"></pre>
  <script src="${pageContext.request.contextPath}/js/app.js"></script>
</body>
</html>
