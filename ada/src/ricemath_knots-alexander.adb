with Ricemath_Knots.Braids;

package body Ricemath_Knots.Alexander
  with SPARK_Mode => On
is
   package B is new Ricemath_Knots.Braids;
   use type Interfaces.Integer_64;
   use type Interfaces.Integer_32;
   type Wide is mod 2**128;
   P : constant Wide := 2**61 - 1;
   type Vector is array (Natural range 0 .. 19) of Wide;
   type Matrix is array (Natural range 0 .. 18, 0 .. 18) of Wide;
   type Arc_Map is array (Natural range 0 .. 40) of Natural;
   function Mul (A, B : Wide) return Wide
   is (A * B mod P);
   function Sub (A, B : Wide) return Wide
   is ((A + P - B mod P) mod P);
   function Inverse (V : Wide) return Wide;
   function Inverse (V : Wide) return Wide is
      Base  : Wide := V mod P;
      Power : Wide := P - 2;
      R     : Wide := 1;
   begin
      while Power > 0 loop
         if Power mod 2 = 1 then
            R := Mul (R, Base);
         end if;
         Base := Mul (Base, Base);
         Power := Power / 2;
      end loop;
      return R;
   end Inverse;
   function Det (Input : Matrix; N : Natural) return Wide;
   function Det (Input : Matrix; N : Natural) return Wide is
      M                          : Matrix := Input;
      R                          : Wide := 1;
      Pivot, Scale, Factor, Temp : Wide;
      Row                        : Natural;
   begin
      for K in 0 .. N - 1 loop
         Row := K;
         while Row < N and then M (Row, K) = 0 loop
            Row := Row + 1;
         end loop;
         if Row = N then
            return 0;
         end if;
         if Row /= K then
            for J in 0 .. N - 1 loop
               Temp := M (K, J);
               M (K, J) := M (Row, J);
               M (Row, J) := Temp;
            end loop;
            R := Sub (0, R);
         end if;
         Pivot := M (K, K);
         R := Mul (R, Pivot);
         Scale := Inverse (Pivot);
         for I in K + 1 .. N - 1 loop
            Factor := Mul (M (I, K), Scale);
            for J in K .. N - 1 loop
               M (I, J) := Sub (M (I, J), Mul (Factor, M (K, J)));
            end loop;
         end loop;
      end loop;
      return R;
   end Det;
   function Arcs (Pd : Pd_Code) return Arc_Map;
   function Arcs (Pd : Pd_Code) return Arc_Map is
      Starts  : array (Natural range 0 .. 40) of Boolean := [others => False];
      Next, R : Arc_Map := [others => 0];
      Arc, E  : Natural := 0;
   begin
      for X in 0 .. Pd.Count - 1 loop
         declare
            S : constant Roles := B.Get_Roles (Pd, X);
         begin
            Starts (Natural (S.Under_Out)) := True;
            Next (Natural (S.Under_In)) := Natural (S.Under_Out);
            Next (Natural (S.Over_In)) := Natural (S.Over_Out);
         end;
      end loop;
      for Start in 1 .. 2 * Pd.Count loop
         if Starts (Start) then
            E := Start;
            loop
               R (E) := Arc;
               E := Next (E);
               exit when Starts (E);
            end loop;
            Arc := Arc + 1;
         end if;
      end loop;
      return R;
   end Arcs;
   function Sample (Pd : Pd_Code; Arc : Arc_Map; T : Wide) return Wide;
   function Sample (Pd : Pd_Code; Arc : Arc_Map; T : Wide) return Wide is
      M : Matrix := [others => [others => 0]];
      N : constant Natural := Pd.Count - 1;
      procedure Add (X : Natural; E : Edge_Label; V : Wide);
      procedure Add (X : Natural; E : Edge_Label; V : Wide) is
         C : constant Natural := Arc (Natural (E));
      begin
         if C < N then
            M (X, C) := (M (X, C) + V) mod P;
         end if;
      end Add;
   begin
      for X in 0 .. N - 1 loop
         declare
            S : constant Roles := B.Get_Roles (Pd, X);
         begin
            Add (X, S.Over_In, Sub (1, T));
            Add (X, S.Under_In, (if S.Positive then T else P - 1));
            Add (X, S.Under_Out, (if S.Positive then P - 1 else T));
         end;
      end loop;
      return Det (M, N);
   end Sample;
   function Normalize (C : Vector) return Poly_Results.Result;
   function Normalize (C : Vector) return Poly_Results.Result is
      Values   : array (Natural range 0 .. 19) of Long_Long_Integer;
      Sum      : Long_Long_Integer := 0;
      First    : Natural := 20;
      Last     : Natural := 0;
      Out_Poly : Laurent_Poly;
   begin
      for J in C'Range loop
         Values (J) :=
           (if C (J) > P / 2
            then -Long_Long_Integer (P - C (J))
            else Long_Long_Integer (C (J)));
         Sum := Sum + Values (J);
         if Values (J) /= 0 then
            First := Natural'Min (First, J);
            Last := J;
         end if;
      end loop;
      if First = 20 or else Sum not in -1 | 1 or else (Last - First) mod 2 /= 0
      then
         declare
            Reason : constant String :=
              "the Alexander minor cannot be normalized";
         begin
            return
              (False,
               No_Value,
               0,
               Reason'Length,
               (No_Value, 0, Reason'Length, Reason));
         end;
      end if;
      Out_Poly.Low := -Interfaces.Integer_32 ((Last - First) / 2);
      Out_Poly.Length := Last - First + 1;
      for J in First .. Last loop
         Out_Poly.Coeffs (J - First) :=
           Interfaces.Integer_64 (Values (J) * Sum);
      end loop;
      return (True, No_Value, 0, 0, Out_Poly);
   end Normalize;
   function Alexander_Polynomial (Pd : Pd_Code) return Poly_Results.Result is
      D, C          : Vector := [others => 0];
      Arc           : Arc_Map;
      Previous, Old : Wide;
      function Fail (Reason : String) return Poly_Results.Result
      is (False,
          Invalid_Input,
          2,
          Reason'Length,
          (Invalid_Input, 2, Reason'Length, Reason, "pd"));
   begin
      if B.Component_Count (Pd) /= 1 then
         return Fail ("the diagram must be a knot");
      end if;
      if Pd.Count > Max_Alexander_Crossings then
         return Fail ("too many crossings for the Alexander polynomial");
      end if;
      if Pd.Count = 0 then
         C (0) := 1;
         return Normalize (C);
      end if;
      Arc := Arcs (Pd);
      for K in 0 .. Pd.Count - 1 loop
         D (K) := Sample (Pd, Arc, Wide (K));
      end loop;
      for Order in 1 .. Pd.Count - 1 loop
         for J in reverse Order .. Pd.Count - 1 loop
            D (J) := Mul (Sub (D (J), D (J - 1)), Inverse (Wide (Order)));
         end loop;
      end loop;
      C (0) := D (Pd.Count - 1);
      for K in reverse 0 .. Pd.Count - 2 loop
         Previous := 0;
         for Cell of C loop
            Old := Cell;
            Cell := Sub (Previous, Mul (Old, Wide (K)));
            Previous := Old;
         end loop;
         C (0) := (C (0) + D (K)) mod P;
      end loop;
      return Normalize (C);
   end Alexander_Polynomial;
   function Low_Exponent (P : Laurent_Poly) return Integer
   is (Integer (P.Low));
   function High_Exponent (P : Laurent_Poly) return Integer
   is (Integer (P.Low) + P.Length - 1);
   function Coefficient
     (P : Laurent_Poly; E : Integer) return Interfaces.Integer_64
   is (if E < Low_Exponent (P) or E > High_Exponent (P)
       then 0
       else P.Coeffs (E - Low_Exponent (P)));
   function Conway_Polynomial (Pd : Pd_Code) return Poly_Results.Result is
      Dpoly                   : constant Poly_Results.Result :=
        Alexander_Polynomial (Pd);
      type Work is array (Natural range 0 .. 20) of Long_Long_Long_Integer;
      Prev, Curr, Next, Out_C : Work := [others => 0];
      Out_Poly                : Laurent_Poly;
   begin
      if not Dpoly.Has_Value then
         return Dpoly;
      end if;
      Prev (0) := 2;
      Curr (0) := 2;
      Curr (2) := 1;
      Out_C (0) := Long_Long_Long_Integer (Coefficient (Dpoly.Value, 0));
      for K in 1 .. High_Exponent (Dpoly.Value) loop
         for J in Work'Range loop
            Out_C (J) :=
              Out_C (J)
              + Curr (J)
                * Long_Long_Long_Integer (Coefficient (Dpoly.Value, K));
            Next (J) :=
              2 * Curr (J) - Prev (J) + (if J >= 2 then Curr (J - 2) else 0);
         end loop;
         Prev := Curr;
         Curr := Next;
      end loop;
      Out_Poly.Length := 1;
      for J in Work'Range loop
         if Out_C (J)
            not in Long_Long_Long_Integer (Interfaces.Integer_64'First)
                 .. Long_Long_Long_Integer (Interfaces.Integer_64'Last)
         then
            return
              (False,
               No_Value,
               0,
               28,
               (No_Value, 0, 28, "integer overflow or capacity"));
         end if;
         Out_Poly.Coeffs (J) := Interfaces.Integer_64 (Out_C (J));
         if Out_C (J) /= 0 then
            Out_Poly.Length := J + 1;
         end if;
      end loop;
      return (True, No_Value, 0, 0, Out_Poly);
   end Conway_Polynomial;
   function Knot_Determinant (Pd : Pd_Code) return Scalar_Results.Result is
      D   : constant Poly_Results.Result := Alexander_Polynomial (Pd);
      Sum : Long_Long_Integer := 0;
   begin
      if not D.Has_Value then
         return (False, D.Kind, D.Name_Length, D.Reason_Length, D.Fault);
      end if;
      for E in Low_Exponent (D.Value) .. High_Exponent (D.Value) loop
         Sum :=
           Sum
           + Long_Long_Integer (Coefficient (D.Value, E))
             * (if E mod 2 = 0 then 1 else -1);
      end loop;
      return (True, No_Value, 0, 0, Interfaces.Unsigned_64 (abs Sum));
   end Knot_Determinant;
   function Arf_Invariant (Pd : Pd_Code) return Scalar_Results.Result is
      C : constant Poly_Results.Result := Conway_Polynomial (Pd);
   begin
      if not C.Has_Value then
         return (False, C.Kind, C.Name_Length, C.Reason_Length, C.Fault);
      end if;
      return
        (True,
         No_Value,
         0,
         0,
         Interfaces.Unsigned_64 (Coefficient (C.Value, 2) mod 2));
   end Arf_Invariant;
end Ricemath_Knots.Alexander;
