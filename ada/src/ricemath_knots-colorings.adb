with Ricemath_Knots.Braids;

package body Ricemath_Knots.Colorings
  with SPARK_Mode => On
is
   package B is new Braids;
   use type Interfaces.Unsigned_32;
   use type Interfaces.Unsigned_16;
   subtype Word is Long_Long_Integer;
   subtype U32 is Interfaces.Unsigned_32;
   type Line is array (Natural range 0 .. 127) of Interfaces.Unsigned_16;
   type Matrix is array (Natural range 0 .. 63) of Line;
   type Owners is array (Natural range 0 .. 128) of Natural;
   type Open_Edges is array (Natural range 0 .. 128) of Boolean;
   Overflow_Text : constant String :=
     "the result or an intermediate value does not fit the integer type";
   function Good (V : Coloring_Count) return Count_Results.Result
   is (True, No_Value, 0, 0, V);
   function Prime (P : U32) return Boolean;
   function Prime (P : U32) return Boolean is
      D : U32 := 3;
   begin
      if P < 2 or P >= 65536 then
         return False;
      elsif P = 2 then
         return True;
      elsif P mod 2 = 0 then
         return False;
      end if;
      while D * D <= P loop
         if P mod D = 0 then
            return False;
         end if;
         D := D + 2;
      end loop;
      return True;
   end Prime;
   function Power
     (Base : Word; Exponent : Natural) return Count_Results.Result;
   function Power (Base : Word; Exponent : Natural) return Count_Results.Result
   is
      Acc    : Coloring_Count := 1;
      Factor : Coloring_Count := Coloring_Count (Base);
      E      : Natural := Exponent;
   begin
      while E > 0 loop
         if E mod 2 = 1 then
            if Acc > Coloring_Count'Last / Factor then
               return Count_Results.Unavailable (Overflow_Text);
            end if;
            Acc := Acc * Factor;
         end if;
         E := E / 2;
         exit when E = 0;
         if Factor > Coloring_Count'Last / Factor then
            return Count_Results.Unavailable (Overflow_Text);
         end if;
         Factor := Factor * Factor;
      end loop;
      return Good (Acc);
   end Power;
   function Next_Edge (Pd : Pd_Code; E : Positive) return Positive;
   function Next_Edge (Pd : Pd_Code; E : Positive) return Positive is
      First : Positive := E;
   begin
      if E < 2 * Pd.Count and then not Pd.Starts (E) then
         return E + 1;
      end if;
      while not Pd.Starts (First - 1) loop
         First := First - 1;
      end loop;
      return First;
   end Next_Edge;
   procedure Paint
     (Pd    : Pd_Code;
      Opens : Open_Edges;
      Owner : in out Owners;
      Start : Positive;
      Id    : Natural);
   procedure Paint
     (Pd    : Pd_Code;
      Opens : Open_Edges;
      Owner : in out Owners;
      Start : Positive;
      Id    : Natural)
   is
      E : Positive := Start;
   begin
      for I in 1 .. 128 loop
         exit when Owner (E) /= 128;
         Owner (E) := Id;
         E := Next_Edge (Pd, E);
         exit when Opens (E);
      end loop;
   end Paint;
   procedure Build
     (Pd : Pd_Code; Q : Word; M : out Matrix; Width : out Natural);
   procedure Build
     (Pd : Pd_Code; Q : Word; M : out Matrix; Width : out Natural)
   is
      Owner  : Owners := [others => 128];
      Opens  : Open_Edges := [others => False];
      Closed : constant Open_Edges := [others => False];
      R      : Roles;
      procedure Add (X : Natural; Edge : Edge_Label; Coeff : Word);
      procedure Add (X : Natural; Edge : Edge_Label; Coeff : Word) is
         C : constant Natural := Owner (Natural (Edge));
      begin
         M (X) (C) :=
           Interfaces.Unsigned_16 ((Word (M (X) (C)) + Coeff) mod Q);
      end Add;
   begin
      M := [others => [others => 0]];
      Width := Pd.Count;
      for X in 0 .. Pd.Count - 1 loop
         Opens (Natural (B.Get_Roles (Pd, X).Under_Out)) := True;
      end loop;
      for X in 0 .. Pd.Count - 1 loop
         Paint (Pd, Opens, Owner, Positive (B.Get_Roles (Pd, X).Under_Out), X);
      end loop;
      for E in 1 .. 2 * Pd.Count loop
         if Owner (E) = 128 then
            Paint (Pd, Closed, Owner, E, Width);
            Width := Width + 1;
         end if;
      end loop;
      for X in 0 .. Pd.Count - 1 loop
         R := B.Get_Roles (Pd, X);
         Add (X, R.Over_In, 2);
         Add (X, R.Under_In, Q - 1);
         Add (X, R.Under_Out, Q - 1);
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
   function Mod_Power (Base, Exponent, P : Word) return Word;
   function Mod_Power (Base, Exponent, P : Word) return Word is
      Acc    : Word := 1;
      Factor : Word := Base;
      E      : Word := Exponent;
   begin
      while E > 0 loop
         if E mod 2 = 1 then
            Acc := (Acc * Factor) mod P;
         end if;
         E := E / 2;
         if E > 0 then
            Factor := (Factor * Factor) mod P;
         end if;
      end loop;
      return Acc;
   end Mod_Power;
   function Nullity (Pd : Pd_Code; P : Word) return Natural;
   function Nullity (Pd : Pd_Code; P : Word) return Natural is
      M                  : Matrix;
      Width, Rank, Pivot : Natural;
      Temp               : Line;
      Inv, Factor        : Word;
   begin
      Build (Pd, P, M, Width);
      Rank := 0;
      for Col in 0 .. Width - 1 loop
         Pivot := Rank;
         while Pivot < Pd.Count and then M (Pivot) (Col) = 0 loop
            Pivot := Pivot + 1;
         end loop;
         if Pivot < Pd.Count then
            Temp := M (Rank);
            M (Rank) := M (Pivot);
            M (Pivot) := Temp;
            Inv := Mod_Power (Word (M (Rank) (Col)), P - 2, P);
            for C in 0 .. Width - 1 loop
               M (Rank) (C) :=
                 Interfaces.Unsigned_16 ((Word (M (Rank) (C)) * Inv) mod P);
            end loop;
            for R in 0 .. Pd.Count - 1 loop
               if R /= Rank then
                  Factor := Word (M (R) (Col));
                  for C in 0 .. Width - 1 loop
                     M (R) (C) :=
                       Interfaces.Unsigned_16
                         ((Word (M (R) (C))
                           + P
                           - (Factor * Word (M (Rank) (C))) mod P)
                          mod P);
                  end loop;
               end if;
            end loop;
            Rank := Rank + 1;
         end if;
      end loop;
      return Width - Rank;
   end Nullity;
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
   procedure Find_Pivot
     (M                   : Matrix;
      Height, Width, Rank : Natural;
      P                   : Word;
      Row, Col            : out Natural;
      Found               : out Boolean);
   procedure Find_Pivot
     (M                   : Matrix;
      Height, Width, Rank : Natural;
      P                   : Word;
      Row, Col            : out Natural;
      Found               : out Boolean)
   is
      Best : Natural := Natural'Last;
      V    : Natural;
   begin
      Found := False;
      Row := Rank;
      Col := Rank;
      for R in Rank .. Height - 1 loop
         for C in Rank .. Width - 1 loop
            if M (R) (C) /= 0 then
               V := Valuation (Word (M (R) (C)), P);
               if V < Best then
                  Row := R;
                  Col := C;
                  Best := V;
                  Found := True;
               end if;
            end if;
         end loop;
      end loop;
   end Find_Pivot;
   function Kernel
     (Pd : Pd_Code; P, Q : Word; Exponent : Natural) return Natural;
   function Kernel
     (Pd : Pd_Code; P, Q : Word; Exponent : Natural) return Natural
   is
      M                    : Matrix;
      Width, Row, Col, V   : Natural;
      Rank, Total          : Natural := 0;
      Found                : Boolean;
      Temp                 : Line;
      Cell                 : Interfaces.Unsigned_16;
      Divisor, Inv, Factor : Word;
   begin
      Build (Pd, Q, M, Width);
      while Rank < Natural'Min (Pd.Count, Width) loop
         Find_Pivot (M, Pd.Count, Width, Rank, P, Row, Col, Found);
         exit when not Found;
         Temp := M (Rank);
         M (Rank) := M (Row);
         M (Row) := Temp;
         for R in M'Range loop
            Cell := M (R) (Rank);
            M (R) (Rank) := M (R) (Col);
            M (R) (Col) := Cell;
         end loop;
         V := Valuation (Word (M (Rank) (Rank)), P);
         Divisor := P**V;
         Inv := Inverse (Word (M (Rank) (Rank)) / Divisor, Q);
         for C in Rank .. Width - 1 loop
            M (Rank) (C) :=
              Interfaces.Unsigned_16 ((Word (M (Rank) (C)) * Inv) mod Q);
         end loop;
         for R in Rank + 1 .. Pd.Count - 1 loop
            Factor := Word (M (R) (Rank)) / Divisor;
            for C in Rank .. Width - 1 loop
               M (R) (C) :=
                 Interfaces.Unsigned_16
                   ((Word (M (R) (C))
                     + Q
                     - (Factor * Word (M (Rank) (C))) mod Q)
                    mod Q);
            end loop;
         end loop;
         for C in Rank + 1 .. Width - 1 loop
            M (Rank) (C) := 0;
         end loop;
         Total := Total + V;
         Rank := Rank + 1;
      end loop;
      return Total + Exponent * (Width - Rank);
   end Kernel;
   function Fox_Coloring_Count
     (Pd : Pd_Code; P : U32) return Count_Results.Result is
   begin
      if not Prime (P) then
         return Count_Results.Invalid ("p", "must be a prime below 2^16");
      end if;
      return Power (Word (P), Nullity (Pd, Word (P)));
   end Fox_Coloring_Count;
   function Is_Tricolorable (Pd : Pd_Code) return Boolean
   is (Nullity (Pd, 3) >= 2);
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
               declare
                  Factor : constant Count_Results.Result := Power (P, E);
               begin
                  if not Factor.Has_Value then
                     return Factor;
                  elsif Result > Coloring_Count'Last / Factor.Value then
                     return Count_Results.Unavailable (Overflow_Text);
                  end if;
                  Result := Result * Factor.Value;
               end;
            elsif E > Exponent then
               return Good (1);
            end if;
         end if;
         P := P + 1;
      end loop;
      return Good (Result);
   end Coloring_Mod;
   function Fox_Coloring_Count_Mod
     (Pd : Pd_Code; N : U32) return Count_Results.Result
   is (Coloring_Mod (Pd, N, True));
   function Is_Fox_Colorable
     (Pd : Pd_Code; N : U32) return Boolean_Results.Result
   is
      R : constant Count_Results.Result := Coloring_Mod (Pd, N, False);
   begin
      if not R.Has_Value then
         return Boolean_Results.Invalid (R.Fault.Name, R.Fault.Reason);
      end if;
      return (True, No_Value, 0, 0, R.Value /= 0);
   end Is_Fox_Colorable;
end Ricemath_Knots.Colorings;
