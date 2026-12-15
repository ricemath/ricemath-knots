--  Exact replay and independent identities for both real instances.
with AUnit.Assertions;      use AUnit.Assertions;
with Ada.Strings;           use Ada.Strings;
with Ada.Strings.Fixed;     use Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader;        use Fixture_Reader;
with Interfaces;
with Ricemath_Knots;
with Ricemath_Knots.Braids;
with Ricemath_Knots.Colorings;
with Ricemath_Knots.Alexander;

procedure Check_Colorings
  (Test : in out AUnit.Test_Fixtures.Test_Fixture'Class)
is
   pragma Unreferenced (Test);
   package K is new Ricemath_Knots (Real);
   package B is new K.Braids;
   package C is new K.Colorings;
   package A is new K.Alexander;
   use K;
   use B;
   use C;
   use type Interfaces.Unsigned_32;
   subtype U32 is Interfaces.Unsigned_32;
   type Moduli is array (Positive range <>) of U32;
   Primes  : constant Moduli := [2, 3, 5, 7, 11, 13];
   function Numbers (S : String) return Integer_Array;
   function Numbers (S : String) return Integer_Array is
      V     : Integer_Array (0 .. S'Length) := [others => 0];
      N     : Natural := 0;
      First : Integer := S'First;
   begin
      if S = "-" then
         return V (1 .. 0);
      end if;
      for I in S'Range loop
         if S (I) = ',' or S (I) = ';' then
            V (N) := Integer'Value (S (First .. I - 1));
            N := N + 1;
            First := I + 1;
         end if;
      end loop;
      V (N) := Integer'Value (S (First .. S'Last));
      return V (0 .. N);
   end Numbers;
   function Failed (E : K.Error) return Replay_Value
   is (To_Unbounded_String ("-"),
       To_Unbounded_String
         (if E.Kind = No_Value then "NoValue" else "InvalidInput:" & E.Name));
   function Value (V : Coloring_Count) return Replay_Value
   is (To_Unbounded_String (Trim (Coloring_Count'Image (V), Both)),
       To_Unbounded_String ("-"));
   function Evaluate (F : Row) return Replay_Value;
   function Evaluate (F : Row) return Replay_Value is
      D : constant Pd_Results.Result := New_Pd (Numbers (F (3)));
      N : constant U32 := (if F (5) = "-" then 0 else U32'Value (F (5)));
   begin
      if not D.Has_Value then
         return Failed (D.Fault);
      end if;
      if F (1) = "is_tricolorable" then
         return Value (Boolean'Pos (Is_Tricolorable (D.Value)));
      elsif F (1) = "is_fox_colorable" then
         declare
            R : constant Boolean_Results.Result :=
              Is_Fox_Colorable (D.Value, N);
         begin
            return
              (if R.Has_Value
               then Value (Boolean'Pos (R.Value))
               else Failed (R.Fault));
         end;
      else
         declare
            R : constant Count_Results.Result :=
              (if F (1) = "fox_coloring_count"
               then Fox_Coloring_Count (D.Value, N)
               else Fox_Coloring_Count_Mod (D.Value, N));
         begin
            return (if R.Has_Value then Value (R.Value) else Failed (R.Fault));
         end;
      end if;
   end Evaluate;
   function Replay is new Replay_Exact (Evaluate);
   function Closure
     (Strands : Integer; Letters : Integer_Array) return Pd_Code;
   function Closure (Strands : Integer; Letters : Integer_Array) return Pd_Code
   is
      W : constant Word_Results.Result := New_Braid (Strands, Letters);
      D : constant Pd_Results.Result := Braid_Closure (W.Value);
   begin
      Assert (D.Has_Value, "closure builds");
      return D.Value;
   end Closure;
   function Count (D : Pd_Code; N : U32) return Coloring_Count;
   function Count (D : Pd_Code; N : U32) return Coloring_Count is
      R : constant Count_Results.Result := Fox_Coloring_Count (D, N);
   begin
      Assert (R.Has_Value, "prime count exists");
      return R.Value;
   end Count;
   procedure Check_Replay (Path, Name : String; Rows, Errors : Natural);
   procedure Check_Replay (Path, Name : String; Rows, Errors : Natural) is
      T : constant Table := Read_File (Path);
      R : constant Replay_Report := Replay (T, Name);
   begin
      Assert
        (R.Rows = Rows and R.Error_Rows = Errors and R.Failures = 0,
         Name
         & " rows/errors/failures"
         & Natural'Image (R.Rows)
         & Natural'Image (R.Error_Rows)
         & Natural'Image (R.Failures));
   end Check_Replay;
   Unknot  : constant Pd_Code := New_Pd ([1 .. 0 => 0]).Value;
   Trefoil : constant Pd_Code := Closure (2, [1, 1, 1]);
   Eight   : constant Pd_Code := Closure (3, [1, -2, 1, -2]);
   Split   : constant Pd_Code := Closure (4, [1, 1, 1, 3, 3, 3]);
   procedure Check_Properties;
   procedure Check_Properties is
   begin
      --  Given braid diagrams, when counted, then route P identities hold.
      Assert
        (not Is_Tricolorable (Unknot)
         and Is_Tricolorable (Trefoil)
         and not Is_Tricolorable (Eight)
         and Is_Tricolorable (Split),
         "tri");
      Assert (Count (Trefoil, 3) = 9 and Count (Eight, 5) = 25, "knot counts");
      for P of Primes loop
         Assert (Count (Unknot, P) = Coloring_Count (P), "unknot");
         Assert (Count (Split, P) = Count (Trefoil, P)**2, "split product");
         for Size in 3 .. 7 loop
            if Size mod 2 = 1 then
               declare
                  D    : constant Pd_Code := Closure (2, [1 .. Size => 1]);
                  Want : constant Coloring_Count :=
                    Coloring_Count (P)
                    * (if P = U32 (Size) then Coloring_Count (P) else 1);
               begin
                  Assert (Count (D, P) = Want, "torus determinant");
               end;
            end if;
         end loop;
      end loop;
   end Check_Properties;
   procedure Check_Refused;
   procedure Check_Refused is
   begin
      --  Given refused primes, when counted, then named errors match Rust.
      for P of
        Moduli'
          [0,
           1,
           4,
           6,
           9,
           10,
           15,
           21,
           25,
           49,
           121,
           65534,
           65536,
           65537,
           U32'Last]
      loop
         declare
            R : constant Count_Results.Result :=
              Fox_Coloring_Count (Trefoil, P);
         begin
            Assert
              (not R.Has_Value
               and then R.Fault.Kind = Invalid_Input
               and then R.Fault.Name = "p"
               and then R.Fault.Reason = "must be a prime below 2^16",
               "bad p");
         end;
      end loop;
   end Check_Refused;
   procedure Check_Composite;
   procedure Check_Composite is
      T : constant Table := Read_File ("tests/data/coloring_mod.tsv");
      D : Pd_Code := Unknot;
      type Pair is array (1 .. 2) of U32;
      type Pairs is array (Positive range <>) of Pair;
      function Gcd (A, B : Coloring_Count) return Coloring_Count;
      function Gcd (A, B : Coloring_Count) return Coloring_Count is
         X    : Coloring_Count := A;
         Y    : Coloring_Count := B;
         Temp : Coloring_Count;
      begin
         while Y /= 0 loop
            Temp := X mod Y;
            X := Y;
            Y := Temp;
         end loop;
         return X;
      end Gcd;
   begin
      --  Given composite diagrams, when counted, then CRT and flags agree.
      for F of T.Rows loop
         if F (1) = "fox_coloring_count_mod" and F (5) = "2" and F (6) = "-"
         then
            D := New_Pd (Numbers (F (3))).Value;
            for P of Moduli'[2, 3, 5, 7, 65521] loop
               Assert
                 (Fox_Coloring_Count_Mod (D, P).Value = Count (D, P),
                  "prime agreement");
            end loop;
            for N of
              Moduli'[4, 6, 8, 9, 12, 15, 25, 27, 32768, 59049, 65534, 65535]
            loop
               declare
                  V   : constant Coloring_Count :=
                    Fox_Coloring_Count_Mod (D, N).Value;
                  Det : constant A.Scalar_Results.Result :=
                    A.Knot_Determinant (D);
               begin
                  Assert
                    (V mod Coloring_Count (N) = 0, "constant colors divide");
                  Assert
                    (Is_Fox_Colorable (D, N).Value = (V > Coloring_Count (N)),
                     "nonconstant flag");
                  if Det.Has_Value
                    and then Gcd
                               (Coloring_Count (Det.Value), Coloring_Count (N))
                             = 1
                  then
                     Assert (V = Coloring_Count (N), "coprime determinant");
                  end if;
               end;
            end loop;
            for P of Pairs'[[3, 4], [8, 9], [25, 27], [255, 257]] loop
               Assert
                 (Fox_Coloring_Count_Mod (D, P (1) * P (2)).Value
                  = Fox_Coloring_Count_Mod (D, P (1)).Value
                    * Fox_Coloring_Count_Mod (D, P (2)).Value,
                  "CRT");
            end loop;
         end if;
      end loop;
      for N of Moduli'[2, 4, 27, 65535] loop
         Assert
           (Fox_Coloring_Count_Mod (Unknot, N).Value = Coloring_Count (N)
            and not Is_Fox_Colorable (Unknot, N).Value,
            "composite unknot");
      end loop;
   end Check_Composite;
   function Enumerate
     (Strands : Positive; Letters : Integer_Array; N : Natural)
      return Coloring_Count;
   function Enumerate
     (Strands : Positive; Letters : Integer_Array; N : Natural)
      return Coloring_Count
   is
      type Colors is array (1 .. Strands) of Natural;
      Top, Bottom                      : Colors;
      Remaining, Position, Left, Right : Natural;
      Total                            : Coloring_Count := 0;
   begin
      for Assignment in 0 .. N**Strands - 1 loop
         Remaining := Assignment;
         for C of Top loop
            C := Remaining mod N;
            Remaining := Remaining / N;
         end loop;
         Bottom := Top;
         for L of Letters loop
            Position := abs L;
            Left := Bottom (Position);
            Right := Bottom (Position + 1);
            Bottom (Position) :=
              (if L > 0 then (2 * Left + N - Right) mod N else Right);
            Bottom (Position + 1) :=
              (if L > 0 then Left else (2 * Right + N - Left) mod N);
         end loop;
         Total := Total + Boolean'Pos (Top = Bottom);
      end loop;
      return Total;
   end Enumerate;
   procedure Check_Assignments;
   procedure Check_Assignments is
      procedure Check (Strands : Positive; Letters : Integer_Array);
      procedure Check (Strands : Positive; Letters : Integer_Array) is
         D : constant Pd_Code := Closure (Strands, Letters);
      begin
         for N of Moduli'[4, 6, 8, 9, 12, 16, 25, 27] loop
            declare
               Want : constant Coloring_Count :=
                 Enumerate (Strands, Letters, Natural (N));
            begin
               Assert
                 (Fox_Coloring_Count_Mod (D, N).Value = Want, "enumeration");
               Assert
                 (Is_Fox_Colorable (D, N).Value = (Want > Coloring_Count (N)),
                  "enumerated flag");
            end;
         end loop;
      end Check;
   begin
      --  Given short braids, when counted, then every color assignment agrees.
      Check (2, [1, 1]);
      Check (2, [1, 1, 1]);
      Check (2, [1 .. 9 => 1]);
      Check (3, [1, -2, 1, -2]);
      Check (3, [1, 2, 1, 2, 1, 2]);
      Check (4, [1, 1, 3, 3]);
   end Check_Assignments;
   procedure Check_Boundaries;
   procedure Check_Boundaries is
      Capacity : constant Pd_Code := Closure (2, [1 .. 64 => 1]);
      Unlink   : constant Pd_Code := Closure (2, [-1, 1]);
   begin
      --  Given the last edge or a free arc, when counted, then it contributes.
      Assert (Count (Capacity, 2) = 4, "last edge");
      for N of Moduli'[2, 3, 4, 9, 25] loop
         Assert
           (Fox_Coloring_Count_Mod (Unlink, N).Value = Coloring_Count (N)**2,
            "free arc");
      end loop;
      --  Given invalid n, when called, then both APIs return the same detail.
      for N of Moduli'[0, 1, 65536, 65537, U32'Last] loop
         declare
            R : constant Count_Results.Result :=
              Fox_Coloring_Count_Mod (Unknot, N);
            F : constant Boolean_Results.Result :=
              Is_Fox_Colorable (Unknot, N);
         begin
            Assert
              (not R.Has_Value
               and then R.Fault.Kind = Invalid_Input
               and then R.Fault.Name = "n"
               and then R.Fault.Reason = "must satisfy 2 <= n < 2^16",
               "bad n");
            Assert
              (not F.Has_Value and then Display (F.Fault) = Display (R.Fault),
               "same n error");
         end;
      end loop;
   end Check_Boundaries;

begin
   --  Given oracle rows, when replayed, then O, X and named errors agree.
   Check_Replay ("tests/fixtures/exact.tsv", "fox_coloring_count", 406, 12);
   Check_Replay ("tests/fixtures/exact.tsv", "is_tricolorable", 71, 6);
   --  Composite replay checks its row counts below without copying values.
   for Name of Row'(Field_Vectors.To_Vector ("fox_coloring_count_mod", 1)) loop
      declare
         T : constant Table := Read_File ("tests/data/coloring_mod.tsv");
      begin
         Assert
           (Replay (T, Name).Rows = 137 and Replay (T, Name).Failures = 0,
            Name & " composite replay");
         Assert
           (Replay (T, "is_fox_colorable").Rows = 137
            and Replay (T, "is_fox_colorable").Failures = 0,
            "colorable replay");
      end;
   end loop;
   Check_Properties;
   Check_Refused;
   Check_Composite;
   Check_Assignments;
   Check_Boundaries;
end Check_Colorings;
