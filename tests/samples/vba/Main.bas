Attribute VB_Name = "Module1"
Option Explicit
Private total As Long

Public Function Fact(ByVal n As Long) As Long
    If n <= 1 Then
        Fact = 1
    Else
        Fact = n * Fact(n - 1)
    End If
End Function

Function Half(ByVal v As Long) As Long
    Half = v / 2
End Function

Sub AddUp(ByVal v As Long)
    total = total + v
End Sub

Sub Main()
    Dim i As Long, s As String
    Dim a(5) As Integer
    ' comment
    For i = 1 To 5
        a(i) = i * i
        Cells(i, 1).Value = a(i)
        AddUp a(i)
    Next i
    Debug.Print "total="; total
    Debug.Print "fact=" & Fact(5)
    Debug.Print Cells(3, 1).Value + Range("A4").Value
    i = 0
    Do While i < 10
        i = i + 1
        If i = 4 Then Exit Do
    Loop
    Debug.Print 7 \ 2; " "; -7 Mod 3; " "; 7 / 2; " "; 6 / 2
    Select Case i
        Case 1, 2
            s = "low"
        Case 3 To 5
            s = "mid"
        Case Else
            s = "high"
    End Select
    Debug.Print UCase(s) & " " & Len(s) & " " & Mid("abcdef", 2, 3)
    With Range("B1")
        .Value = "ok"
    End With
    MsgBox Range("B1").Value
    CurrentDb.Execute "CREATE TABLE t (id INTEGER, name TEXT)"
    DoCmd.RunSQL "INSERT INTO t VALUES (1, 'AL')"
    DoCmd.RunSQL "INSERT INTO t VALUES (2, 'BO')"
    Dim rs As Object
    Set rs = CurrentDb.OpenRecordset("SELECT * FROM t ORDER BY id")
    Do Until rs.EOF
        Debug.Print rs!id & ":" & rs.Fields("name")
        rs.MoveNext
    Loop
    rs.Close
    Dim n As Long
    n = 7 / 2
    Dim g(1, 2) As Long
    g(1, 2) = n * 1.6
    Dim d() As Long
    ReDim d(1)
    d(1) = 2.5
    ReDim Preserve d(3)
    Debug.Print n; " "; g(1, 2); " "; d(1); " "; UBound(d); " "; Half(9)
End Sub
