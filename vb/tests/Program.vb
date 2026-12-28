Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text
Imports System.Text.RegularExpressions
Imports RiceMath.Knots

' A plain console program: each test throws on a failure, and the exit code is then not zero.
' Usage: RiceMath.Knots.Vb.Tests <repository root>
' The program replays the rows of the shared data for one function of each form of the C# class:
' numbers only (knot_determinant), an array of numbers (alexander_polynomial),
' a structure (remove_kinks and mirror), and a rejected input (the kind and the field).
' The C# class has no Single form and no measured number with a standard deviation, so these have no test.
Module Program
    Private ReadOnly Trefoil As PdCode = PdCode.Of({New Integer() {1, 5, 2, 4}, New Integer() {3, 1, 4, 6}, New Integer() {5, 3, 6, 2}})

    Function Main(args As String()) As Integer
        Dim root As String = If(args.Length > 0, args(0), ".")
        Dim failed As Integer = 0
        Dim names As String() = {"errors", "replay", "page"}
        Dim runs As Action() = {AddressOf Errors, Sub() Replay(root), Sub() PageNames(root)}
        For i As Integer = 0 To names.Length - 1
            Try
                runs(i)()
                Console.WriteLine(names(i) & " ok")
            Catch e As Exception
                failed += 1
                Console.Error.WriteLine(names(i) & " FAILED: " & e.Message)
            End Try
        Next
        Return If(failed = 0, 0, 1)
    End Function

    Private Sub Check(ok As Boolean, what As String)
        If Not ok Then
            Throw New InvalidOperationException(what)
        End If
    End Sub

    Private Sub Errors()
        Dim caught As KnotsException = Nothing
        Try
            Knots.Writhe(PdCode.Of({New Integer() {1, 2, 3, 9}}))
        Catch e As KnotsException
            caught = e
        End Try
        Check(caught IsNot Nothing, "no exception for a rejected input")
        Check(caught.Kind = ErrorKind.InvalidInput, "kind " & caught.Kind.ToString())
        Check(caught.Field = "crossings", "field " & caught.Field)
        Check(caught.Reason.Length > 0, "reason")
        Check(caught.Argument = 0, "argument " & caught.Argument)
        Check(Knots.Writhe(Trefoil) <> 0, "the process works after an error")
    End Sub

    Private Function Pd(text As String) As PdCode
        If text = "-" Then
            Return PdCode.Of(New Integer()() {})
        End If
        Dim rows As String() = text.Split(";"c)
        Dim crossings As Integer()() = New Integer(rows.Length - 1)() {}
        For i As Integer = 0 To rows.Length - 1
            crossings(i) = Array.ConvertAll(rows(i).Split(","c), Function(s) Integer.Parse(s, CultureInfo.InvariantCulture))
        Next
        Return PdCode.Of(crossings)
    End Function

    Private Function Lau(p As Laurent) As String
        If p.Coeffs.Length = 0 Then
            Return String.Empty
        End If
        Dim sb As New StringBuilder(p.Low.ToString(CultureInfo.InvariantCulture))
        For Each c As Long In p.Coeffs
            sb.Append(";"c).Append(c.ToString(CultureInfo.InvariantCulture))
        Next
        Return sb.ToString()
    End Function

    Private Function PdText(p As PdCode) As String
        Dim sb As New StringBuilder(p.Crossings.Length.ToString(CultureInfo.InvariantCulture))
        For i As Integer = 0 To p.Crossings.Length - 1
            For Each l As Integer In p.Crossings(i)
                sb.Append(";"c).Append(l.ToString(CultureInfo.InvariantCulture))
            Next
            sb.Append(";"c).Append(CInt(p.Signs(i)).ToString(CultureInfo.InvariantCulture))
        Next
        Return sb.ToString()
    End Function

    Private Function Run(fn As String, row As String()) As String
        Select Case fn
            Case "knot_determinant"
                Return Knots.KnotDeterminant(Pd(row(2))).ToString(CultureInfo.InvariantCulture)
            Case "alexander_polynomial"
                Return Lau(Knots.AlexanderPolynomial(Pd(row(2))))
            Case "mirror"
                Return PdText(Knots.Mirror(Pd(row(2))))
            Case "remove_kinks"
                Dim r As RemovedKinks = Knots.RemoveKinks(Pd(row(2)))
                Return PdText(r.Diagram) & ";" & r.Circles.ToString(CultureInfo.InvariantCulture)
            Case Else
                Return Nothing
        End Select
    End Function

    Private Function ReplayFile(path As String, failures As List(Of String), ByRef errorRows As Integer) As Integer
        Dim rows As Integer = 0
        For Each line As String In File.ReadLines(path)
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.StartsWith("function" & vbTab, StringComparison.Ordinal) OrElse line.Trim().Length = 0 Then
                Continue For
            End If
            Dim row As String() = line.Split(vbTab(0))
            Dim expectedError As String = row(5)
            Dim got As String
            Try
                got = Run(row(0), row)
                If got Is Nothing Then
                    Continue For
                End If
                If expectedError <> "-" Then
                    failures.Add(row(0) & " " & row(1) & ": expected error " & expectedError & ", got " & got)
                    Continue For
                End If
            Catch e As KnotsException
                Dim want As String = If(e.Kind = ErrorKind.NoValue, "NoValue", "InvalidInput:" & e.Field)
                If want <> expectedError Then
                    failures.Add(row(0) & " " & row(1) & ": expected " & expectedError & ", got " & want)
                End If
                errorRows += 1
                rows += 1
                Continue For
            End Try
            rows += 1
            If got <> row(6) Then
                failures.Add(row(0) & " " & row(1) & ": expected " & row(6) & ", got " & got)
            End If
        Next
        Return rows
    End Function

    Private Sub Replay(root As String)
        Dim tests As String = Path.Combine(root, "tests")
        Dim failures As New List(Of String)
        Dim errorRows As Integer = 0
        Dim rows As Integer = ReplayFile(Path.Combine(tests, "fixtures", "exact.tsv"), failures, errorRows)
        Dim files As String() = Directory.GetFiles(Path.Combine(tests, "data"), "*.tsv")
        Array.Sort(files, StringComparer.Ordinal)
        For Each f As String In files
            rows += ReplayFile(f, failures, errorRows)
        Next
        Console.WriteLine("replay rows: " & rows & ", error rows: " & errorRows)
        Check(rows >= 100 AndAlso errorRows > 0, "too few rows replayed")
        Check(failures.Count = 0, String.Join(vbLf, failures.Take(20)) & vbLf & failures.Count & " failures")
    End Sub

    ' Each function name on the page must be a method of the assembly.
    Private Sub PageNames(root As String)
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim methods As New HashSet(Of String)
        For Each m As MethodInfo In GetType(Knots).GetMethods()
            methods.Add(m.Name)
        Next
        Dim seen As Integer = 0
        Dim missing As New StringBuilder()
        For Each m As Match In Regex.Matches(page, "^\| `Knots\.([A-Za-z0-9]+)\(", RegexOptions.Multiline)
            seen += 1
            If Not methods.Contains(m.Groups(1).Value) Then
                missing.Append(m.Groups(1).Value & " is not in the assembly" & vbLf)
            End If
        Next
        Check(seen >= 30, "the page table has only " & seen & " functions")
        Check(missing.Length = 0, missing.ToString())
    End Sub
End Module
