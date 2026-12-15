with Ricemath_Knots.Braids;

package body Ricemath_Knots.Homfly
  with SPARK_Mode => On
is
   package B is new Ricemath_Knots.Braids;
   use Interfaces;
   Overflow : constant String :=
     "the result or an intermediate value does not fit the integer type";
   function Coefficient (P : Poly2; V, Z : Integer) return Integer_64
   is (if V in Poly2_V_Min .. Poly2_V_Max and Z in Poly2_Z_Min .. Poly2_Z_Max
       then P.Coeffs (V, Z)
       else 0);
   function Exponents (P : Poly2; V_Axis : Boolean) return Exponent_Range is
      R : Exponent_Range;
   begin
      for V in P.Coeffs'Range (1) loop
         for Z in P.Coeffs'Range (2) loop
            if P.Coeffs (V, Z) /= 0 then
               declare
                  E : constant Integer := (if V_Axis then V else Z);
               begin
                  R :=
                    (if R.Low > R.High
                     then (E, E)
                     else (Integer'Min (R.Low, E), Integer'Max (R.High, E)));
               end;
            end if;
         end loop;
      end loop;
      return R;
   end Exponents;
   function First_Bad (Pd : Pd_Code) return Integer;
   function First_Bad (Pd : Pd_Code) return Integer is
      Cross : array (Natural range 1 .. 40) of Integer := [others => -1];
      Under : array (Natural range 1 .. 40) of Boolean := [others => False];
      Seen  : array (Natural range 0 .. 19) of Boolean := [others => False];
   begin
      for X in 0 .. Pd.Count - 1 loop
         declare
            R : constant Roles := B.Get_Roles (Pd, X);
         begin
            Cross (Natural (R.Under_In)) := X;
            Cross (Natural (R.Over_In)) := X;
            Under (Natural (R.Under_In)) := True;
         end;
      end loop;
      --  Labels run consecutively along each component, from its smallest edge.
      for E in 1 .. 2 * Pd.Count loop
         declare
            X : constant Integer := Cross (E);
         begin
            if X >= 0 and then not Seen (X) then
               Seen (X) := True;
               if Under (E) then
                  return X;
               end if;
            end if;
         end;
      end loop;
      return -1;
   end First_Bad;
   type Frame is record
      Diagram : Pd_Code;
      V, Z    : Integer := 0;
      Sign    : Integer_64 := 1;
      Extra   : Natural := 0;
      Bad     : Integer := -1;
   end record;
   procedure Unlink (F : Frame; Acc : in out Poly2; Failure : out Natural);
   procedure Unlink (F : Frame; Acc : in out Poly2; Failure : out Natural) is
      Degree : constant Natural := B.Component_Count (F.Diagram) + F.Extra - 1;
      Z      : constant Integer := F.Z - Degree;
      Choose : Integer_64 := 1;
      subtype Wide is Long_Long_Long_Integer;
   begin
      for J in 0 .. Degree loop
         declare
            V   : constant Integer := F.V + 2 * J - Degree;
            C   : constant Integer_64 := F.Sign * Choose;
            Sum : Wide;
         begin
            if V not in Poly2_V_Min .. Poly2_V_Max
              or Z not in Poly2_Z_Min .. Poly2_Z_Max
            then
               Failure := 1;
               return;
            end if;
            Sum := Wide (Acc.Coeffs (V, Z)) + Wide (C);
            if Sum not in Wide (Integer_64'First) .. Wide (Integer_64'Last)
            then
               Failure := 2;
               return;
            end if;
            Acc.Coeffs (V, Z) := Integer_64 (Sum);
            --  Degree <= 39, so the multiplicative binomial fits i64.
            if J < Degree then
               Choose :=
                 -Choose * Integer_64 (Degree - J) / Integer_64 (J + 1);
            end if;
         end;
      end loop;
      Failure := 0;
   end Unlink;
   function Homfly_Polynomial (Pd : Pd_Code) return Poly_Results.Result is
      Stack   : array (Natural range 0 .. 40) of Frame;
      Depth   : Integer := 0;
      Acc     : Poly2;
      F       : Frame;
      Shift   : Integer;
      Failure : Natural;
   begin
      if Pd.Count > Max_Homfly_Crossings then
         return
           Poly_Results.Invalid
             ("pd", "more than MAX_HOMFLY_CROSSINGS crossings");
      end if;
      Stack (0).Diagram := Pd;
      while Depth >= 0 loop
         F := Stack (Depth);
         if F.Bad < 0 then
            F.Bad := First_Bad (F.Diagram);
            if F.Bad < 0 then
               Unlink (F, Acc, Failure);
               if Failure /= 0 then
                  return
                    Poly_Results.Unavailable
                      (if Failure = 1
                       then "an exponent is outside the window of Poly2"
                       else Overflow);
               end if;
               Depth := Depth - 1;
            else
               Stack (Depth) := F;
               Shift :=
                 (if B.Get_Roles (F.Diagram, F.Bad).Positive then 2 else -2);
               declare
                  R : constant B.Pd_Results.Result :=
                    B.Switched (F.Diagram, F.Bad);
               begin
                  if not R.Has_Value then
                     return
                       (False,
                        R.Kind,
                        R.Name_Length,
                        R.Reason_Length,
                        R.Fault);
                  end if;
                  F := (R.Value, F.V + Shift, F.Z, F.Sign, F.Extra, -1);
               end;
               Depth := Depth + 1;
               Stack (Depth) := F;
            end if;
         else
            Shift :=
              (if B.Get_Roles (F.Diagram, F.Bad).Positive then 1 else -1);
            declare
               R : constant B.Smooth_Results.Result :=
                 B.Smoothed (F.Diagram, F.Bad);
            begin
               if not R.Has_Value then
                  return
                    (False, R.Kind, R.Name_Length, R.Reason_Length, R.Fault);
               end if;
               Stack (Depth) :=
                 (R.Value.Diagram,
                  F.V + Shift,
                  F.Z + 1,
                  F.Sign * Integer_64 (Shift),
                  F.Extra + R.Value.Circles,
                  -1);
            end;
         end if;
      end loop;
      return (True, No_Value, 0, 0, Acc);
   end Homfly_Polynomial;
   function Braid_Index_Lower_Bound (Pd : Pd_Code) return Bound_Results.Result
   is
      P : constant Poly_Results.Result := Homfly_Polynomial (Pd);
      R : Exponent_Range;
   begin
      if not P.Has_Value then
         return (False, P.Kind, P.Name_Length, P.Reason_Length, P.Fault);
      end if;
      R := Exponents (P.Value, True);
      if R.Low > R.High then
         return
           Bound_Results.Unavailable ("HOMFLY-PT polynomial has no v range");
      end if;
      return (True, No_Value, 0, 0, (R.High - R.Low) / 2 + 1);
   end Braid_Index_Lower_Bound;
end Ricemath_Knots.Homfly;
