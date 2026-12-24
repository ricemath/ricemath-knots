package body Ricemath_Knots.Laurent_Ops
  with SPARK_Mode => On
is
   use Interfaces;
   type Wide is range -2**127 + 1 .. 2**127 - 1;
   type Wide_Array is array (Natural range 0 .. 2 * Laurent_Terms) of Wide;
   function Zero return Laurent_Poly
   is (Low => 0, Length => 0, Coeffs => [others => 0]);
   function One return Laurent_Poly
   is (Low => 0, Length => 1, Coeffs => [0 => 1, others => 0]);
   procedure Finish
     (W     : Wide_Array;
      Low   : Integer;
      Count : Natural;
      R     : out Laurent_Poly;
      Ok    : in out Boolean)
   with Pre => Count <= Wide_Array'Last + 1;
   procedure Finish
     (W     : Wide_Array;
      Low   : Integer;
      Count : Natural;
      R     : out Laurent_Poly;
      Ok    : in out Boolean)
   is
      First : Natural := 0;
      Last  : Integer := Count - 1;
   begin
      R := Zero;
      if not Ok then
         return;
      end if;
      while First < Count and then W (First) = 0 loop
         First := First + 1;
      end loop;
      if First = Count then
         return;
      end if;
      while W (Last) = 0 loop
         Last := Last - 1;
      end loop;
      if Last - First + 1 > Laurent_Terms
        or else Low + First
                not in Integer (Integer_32'First) .. Integer (Integer_32'Last)
      then
         Ok := False;
         return;
      end if;
      for J in First .. Last loop
         if W (J) not in Wide (Integer_64'First) .. Wide (Integer_64'Last) then
            Ok := False;
            R := Zero;
            return;
         end if;
         R.Coeffs (J - First) := Integer_64 (W (J));
      end loop;
      R.Low := Integer_32 (Low + First);
      R.Length := Last - First + 1;
   end Finish;
   function Make (Low : Integer; C : Coeff_Array) return Laurent_Poly is
      W  : Wide_Array := [others => 0];
      R  : Laurent_Poly;
      Ok : Boolean := True;
   begin
      for J in C'Range loop
         W (J - C'First) := Wide (C (J));
      end loop;
      Finish (W, Low, C'Length, R, Ok);
      return R;
   end Make;
   procedure Shifted
     (P  : Laurent_Poly;
      By : Integer;
      R  : out Laurent_Poly;
      Ok : in out Boolean) is
   begin
      R := P;
      if Ok and then P.Length > 0 then
         if Integer (P.Low) + By
            not in Integer (Integer_32'First) .. Integer (Integer_32'Last)
         then
            Ok := False;
            R := Zero;
         else
            R.Low := Integer_32 (Integer (P.Low) + By);
         end if;
      end if;
   end Shifted;
   procedure Combine
     (A, B : Laurent_Poly;
      Neg  : Boolean;
      R    : out Laurent_Poly;
      Ok   : in out Boolean);
   procedure Combine
     (A, B : Laurent_Poly;
      Neg  : Boolean;
      R    : out Laurent_Poly;
      Ok   : in out Boolean)
   is
      W         : Wide_Array := [others => 0];
      Low, High : Integer;
   begin
      R := Zero;
      if not Ok then
         return;
      end if;
      if A.Length = 0 and B.Length = 0 then
         return;
      end if;
      Low :=
        (if A.Length = 0
         then Integer (B.Low)
         elsif B.Length = 0
         then Integer (A.Low)
         else Integer'Min (Integer (A.Low), Integer (B.Low)));
      High :=
        Integer'Max
          (Integer (A.Low) + A.Length - 1, Integer (B.Low) + B.Length - 1);
      if A.Length = 0 then
         High := Integer (B.Low) + B.Length - 1;
      elsif B.Length = 0 then
         High := Integer (A.Low) + A.Length - 1;
      end if;
      if High - Low + 1 > Laurent_Terms then
         Ok := False;
         return;
      end if;
      for J in 0 .. A.Length - 1 loop
         W (Integer (A.Low) - Low + J) := Wide (A.Coeffs (J));
      end loop;
      for J in 0 .. B.Length - 1 loop
         declare
            At_J : constant Natural := Integer (B.Low) - Low + J;
         begin
            W (At_J) :=
              (if Neg
               then W (At_J) - Wide (B.Coeffs (J))
               else W (At_J) + Wide (B.Coeffs (J)));
         end;
      end loop;
      Finish (W, Low, High - Low + 1, R, Ok);
   end Combine;
   procedure Add
     (A, B : Laurent_Poly; R : out Laurent_Poly; Ok : in out Boolean) is
   begin
      Combine (A, B, False, R, Ok);
   end Add;
   procedure Sub
     (A, B : Laurent_Poly; R : out Laurent_Poly; Ok : in out Boolean) is
   begin
      Combine (A, B, True, R, Ok);
   end Sub;
   procedure Mul
     (A, B : Laurent_Poly; R : out Laurent_Poly; Ok : in out Boolean)
   is
      W : Wide_Array := [others => 0];
   begin
      R := Zero;
      if not Ok or else A.Length = 0 or else B.Length = 0 then
         return;
      end if;
      if A.Length + B.Length - 1 > Wide_Array'Last + 1 then
         Ok := False;
         return;
      end if;
      --  Operands beyond 2**40 are refused so the wide sums cannot overflow.
      for I in 0 .. A.Length - 1 loop
         if A.Coeffs (I) not in -2**40 .. 2**40 then
            Ok := False;
            return;
         end if;
      end loop;
      for J in 0 .. B.Length - 1 loop
         if B.Coeffs (J) not in -2**40 .. 2**40 then
            Ok := False;
            return;
         end if;
      end loop;
      for I in 0 .. A.Length - 1 loop
         for J in 0 .. B.Length - 1 loop
            W (I + J) := W (I + J) + Wide (A.Coeffs (I)) * Wide (B.Coeffs (J));
         end loop;
      end loop;
      Finish
        (W, Integer (A.Low) + Integer (B.Low), A.Length + B.Length - 1, R, Ok);
   end Mul;
   procedure Scale
     (P  : Laurent_Poly;
      K  : Integer_64;
      R  : out Laurent_Poly;
      Ok : in out Boolean)
   is
      W : Wide_Array := [others => 0];
   begin
      R := Zero;
      if not Ok or else P.Length = 0 then
         return;
      end if;
      for J in 0 .. P.Length - 1 loop
         W (J) := Wide (P.Coeffs (J)) * Wide (K);  --  at most 2**126
      end loop;
      Finish (W, Integer (P.Low), P.Length, R, Ok);
   end Scale;
end Ricemath_Knots.Laurent_Ops;
