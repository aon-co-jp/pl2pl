<%@ page contentType="text/html;charset=UTF-8" pageEncoding="UTF-8" %>
<!doctype html>
<html lang="ja">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>COBOL programs</title>
  <link rel="stylesheet" href="${pageContext.request.contextPath}/app/app.css">
  <link rel="stylesheet" href="${pageContext.request.contextPath}/css/style.css">
</head>
<body>
  <div id="root" data-base="${pageContext.request.contextPath}" data-programs="<%= String.join(",", ((java.util.List<?>) request.getAttribute("programs")).stream().map(String::valueOf).toList()) %>"></div>
  <script type="module" src="${pageContext.request.contextPath}/app/app.js"></script>
</body>
</html>
