with Ricemath_Knots.Braids;

package body Ricemath_Knots.Colorings
  with SPARK_Mode => On
is
   package B is new Braids;
   use type Interfaces.Unsigned_32;
   use type Interfaces.Unsigned_16;
   subtype Word is Long_Long_Integer;
   subtype U32 is Interfaces.Unsigned_32;
   subtype Residue is Interfaces.Unsigned_16;
   type Line is array (Natural range 0 .. 127) of Residue;
   type Matrix is array (Natural range 0 .. 63) of Line;
   type Owners is array (Natural range 0 .. 128) of Natural;
   type Open_Edges is array (Natural range 0 .. 128) of Boolean;
   Overflow_Text : constant String :=
     "the result or an intermediate value does not fit the integer type";
   function Good (V : Coloring_Count) return Count_Results.Result
   is (True, No_Value, 0, 0, V);
   function Prime (P : U32) return Boolean
   is (P >= 2
       and then P < 65536
       and then (for all D in U32 range 2 .. 255 =>
                   D * D > P or else P mod D /= 0));
   procedure Build
     (Pd : Pd_Code; Q : Word; M : out Matrix; Width : out Natural);
   procedure Build
     (Pd : Pd_Code; Q : Word; M : out Matrix; Width : out Natural)
   is
      Owner    : Owners := [others => 128];
      Opens    : Open_Edges := [others => False];
      R        : Roles;
      type Triple is array (1 .. 3) of Edge_Label;
      Edges    : Triple;
      E, First : Natural;
   begin
      M := [others => [others => 0]];
      Width := 0;
      for X in 0 .. Pd.Count - 1 loop
         Opens (Natural (B.Get_Roles (Pd, X).Under_Out)) := True;
      end loop;
      --  Paint open arcs first, then components with no under pass.
      for Pass in 1 .. 2 loop
         for Start in 1 .. 2 * Pd.Count loop
            if Owner (Start) = 128 and (Pass = 2 or Opens (Start)) then
               E := Start;
               loop
                  Owner (E) := Width;
                  if E < 2 * Pd.Count and then not Pd.Starts (E) then
                     E := E + 1;
                  else
                     First := E;
                     while not Pd.Starts (First - 1) loop
                        First := First - 1;
                     end loop;
                     E := First;
                  end if;
                  exit when Opens (E) or Owner (E) /= 128;
               end loop;
               Width := Width + 1;
            end if;
         end loop;
      end loop;
      for X in 0 .. Pd.Count - 1 loop
         R := B.Get_Roles (Pd, X);
         Edges := [R.Over_In, R.Under_In, R.Under_Out];
         for I in Edges'Range loop
            E := Owner (Natural (Edges (I)));
            M (X) (E) :=
              Residue
                ((Word (M (X) (E)) + (if I = 1 then 2 else Q - 1)) mod Q);
         end loop;
      end loop;
      Width := Natural'Max (1, Width);
   end Build;
   function Inverse (Value, Q : Word) return Word;
   function Inverse (Value, Q : Word) return Word is
      A              : Word := Value;
      Bv             : Word := Q;
      X              : Word := 1;
      Y              : Word := 0;
      Quotient, Temp : Word;
   begin
      while Bv /= 0 loop
         Quotient := A / Bv;
         Temp := A mod Bv;
         A := Bv;
         Bv := Temp;
         Temp := X - Quotient * Y;
         X := Y;
         Y := Temp;
      end loop;
      return X mod Q;
   end Inverse;
   function Valuation (Value, P : Word) return Natural;
   function Valuation (Value, P : Word) return Natural is
      V : Word := Value;
      E : Natural := 0;
   begin
      while V /= 0 and then V mod P = 0 loop
         V := V / P;
         E := E + 1;
      end loop;
      return E;
   end Valuation;
   function Kernel
     (Pd : Pd_Code; P, Q : Word; Exponent : Natural) return Natural;
   function Kernel
     (Pd : Pd_Code; P, Q : Word; Exponent : Natural) return Natural
   is
      M                        : Matrix;
      Width, Row, Col, V, Best : Natural;
      Rank, Total              : Natural := 0;
      Temp                     : Line;
      Cell                     : Interfaces.Unsigned_16;
      Divisor, Inv, Factor     : Word;
   begin
      Build (Pd, Q, M, Width);
      while Rank < Natural'Min (Pd.Count, Width) loop
         Best := Natural'Last;
         Row := Rank;
         Col := Rank;
         for R in Rank .. Pd.Count - 1 loop
            for C in Rank .. Width - 1 loop
               V := Valuation (Word (M (R) (C)), P);
               if M (R) (C) /= 0 and V < Best then
                  Row := R;
                  Col := C;
                  Best := V;
               end if;
            end loop;
         end loop;
         exit when Best = Natural'Last;
         Temp := M (Rank);
         M (Rank) := M (Row);
         M (Row) := Temp;
         for R in M'Range loop
            Cell := M (R) (Rank);
            M (R) (Rank) := M (R) (Col);
            M (R) (Col) := Cell;
         end loop;
         Divisor := P**Best;
         Inv := Inverse (Word (M (Rank) (Rank)) / Divisor, Q);
         for C in Rank .. Width - 1 loop
            M (Rank) (C) := Residue ((Word (M (Rank) (C)) * Inv) mod Q);
         end loop;
         for R in Rank + 1 .. Pd.Count - 1 loop
            Factor := Word (M (R) (Rank)) / Divisor;
            for C in Rank .. Width - 1 loop
               M (R) (C) :=
                 Residue
                   ((Word (M (R) (C))
                     + Q
                     - (Factor * Word (M (Rank) (C))) mod Q)
                    mod Q);
            end loop;
         end loop;
         Total := Total + Best;
         Rank := Rank + 1;
      end loop;
      return Total + Exponent * (Width - Rank);
   end Kernel;
   function Is_Tricolorable (Pd : Pd_Code) return Boolean
   is (Kernel (Pd, 3, 3, 1) >= 2);
   function Coloring_Mod
     (Pd : Pd_Code; N : U32; Count : Boolean) return Count_Results.Result;
   function Coloring_Mod
     (Pd : Pd_Code; N : U32; Count : Boolean) return Count_Results.Result
   is
      Remaining   : Word := Word (N);
      P           : Word := 2;
      Q           : Word;
      Exponent, E : Natural;
      Result      : Coloring_Count := (if Count then 1 else 0);
   begin
      if N < 2 or N >= 65536 then
         return Count_Results.Invalid ("n", "must satisfy 2 <= n < 2^16");
      end if;
      while Remaining > 1 loop
         if P * P > Remaining then
            P := Remaining;
         end if;
         Q := 1;
         Exponent := 0;
         while Remaining mod P = 0 loop
            Remaining := Remaining / P;
            Q := Q * P;
            Exponent := Exponent + 1;
         end loop;
         if Exponent /= 0 then
            E := Kernel (Pd, P, Q, Exponent);
            if Count then
               for K in 1 .. E loop
                  if Result > Coloring_Count'Last / Coloring_Count (P) then
                     return Count_Results.Unavailable (Overflow_Text);
                  end if;
                  Result := Result * Coloring_Count (P);
               end loop;
            elsif E > Exponent then
               return Good (1);
            end if;
         end if;
         P := P + 1;
      end loop;
      return Good (Result);
   end Coloring_Mod;
   function Fox_Coloring_Count
     (Pd : Pd_Code; P : U32) return Count_Results.Result
   is (if Prime (P)
       then Coloring_Mod (Pd, P, True)
       else Count_Results.Invalid ("p", "must be a prime below 2^16"));
   function Fox_Coloring_Count_Mod
     (Pd : Pd_Code; N : U32) return Count_Results.Result
   is (Coloring_Mod (Pd, N, True));
   function Is_Fox_Colorable
     (Pd : Pd_Code; N : U32) return Boolean_Results.Result
   is
      R : constant Count_Results.Result := Coloring_Mod (Pd, N, False);
   begin
      return
        (if R.Has_Value
         then (True, No_Value, 0, 0, R.Value /= 0)
         else Boolean_Results.Invalid (R.Fault.Name, R.Fault.Reason));
   end Is_Fox_Colorable;
end Ricemath_Knots.Colorings;
