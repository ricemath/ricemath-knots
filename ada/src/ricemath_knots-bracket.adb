with Ricemath_Knots.Laurent_Ops;

package body Ricemath_Knots.Bracket
  with SPARK_Mode => On
is
   use Interfaces;
   package L is new Ricemath_Knots.Laurent_Ops;
   Labels : constant := 2 * Max_Crossings + 1;
   type Parent_Array is array (Natural range 0 .. Labels - 1) of Natural;
   type Count_Row is
     array (Natural range 0 .. Max_Bracket_Crossings) of Natural;
   type Count_Table is array (Natural range 0 .. Labels - 1) of Count_Row;
   function Root (P : Parent_Array; Edge : Natural) return Natural;
   function Root (P : Parent_Array; Edge : Natural) return Natural is
      E : Natural := Edge;
   begin
      while P (E) /= E loop
         E := P (E);
      end loop;
      return E;
   end Root;
   --  Join two edges; M is 1 when two circles merge, else 0.
   procedure Join
     (P : in out Parent_Array; A, B : Edge_Label; M : out Natural);
   procedure Join (P : in out Parent_Array; A, B : Edge_Label; M : out Natural)
   is
      Ra : constant Natural := Root (P, Natural (A));
      Rb : constant Natural := Root (P, Natural (B));
   begin
      if Ra = Rb then
         M := 0;
      else
         P (Natural'Max (Ra, Rb)) := Natural'Min (Ra, Rb);
         M := 1;
      end if;
   end Join;
   function Is_Positive (Pd : Pd_Code; X : Natural) return Boolean
   is ((Pd.Positive and Shift_Left (Unsigned_64'(1), X)) /= 0);
   function Writhe (Pd : Pd_Code) return Integer;
   function Writhe (Pd : Pd_Code) return Integer is
      W : Integer := 0;
   begin
      for X in 0 .. Pd.Count - 1 loop
         W := W + (if Is_Positive (Pd, X) then 1 else -1);
      end loop;
      return W;
   end Writhe;
   function Loop_Value return Laurent_Poly
   is (L.Make (-2, [-1, 0, 0, 0, -1]));
   function Kauffman_Bracket (Pd : Pd_Code) return Poly_Results.Result is
      N           : constant Natural := Pd.Count;
      Counts      : Count_Table := [others => [others => 0]];
      Most        : Natural := 0;
      Parent      : Parent_Array := [for I in Parent_Array'Range => I];
      Loops, A, M : Natural;
      Power       : Laurent_Poly := L.One;
      Total       : Laurent_Poly := L.Zero;
      Term, Tmp   : Laurent_Poly;
      Ok          : Boolean := True;
   begin
      if N > Max_Bracket_Crossings then
         return
           Poly_Results.Invalid
             ("pd", "too many crossings for the bracket state sum");
      end if;
      if N = 0 then
         return (True, No_Value, 0, 0, L.One);
      end if;
      for State in 0 .. 2**N - 1 loop
         for I in 0 .. 2 * N loop
            Parent (I) := I;
         end loop;
         Loops := 2 * N;
         A := 0;
         for X in 0 .. N - 1 loop
            declare
               C : constant Crossing := Pd.Crossings (X);
            begin
               if (State / 2**X) mod 2 = 0 then
                  A := A + 1;
                  Join (Parent, C (0), C (1), M);
                  Loops := Loops - M;
                  Join (Parent, C (2), C (3), M);
                  Loops := Loops - M;
               else
                  Join (Parent, C (0), C (3), M);
                  Loops := Loops - M;
                  Join (Parent, C (1), C (2), M);
                  Loops := Loops - M;
               end if;
            end;
         end loop;
         Counts (Loops) (A) := Counts (Loops) (A) + 1;
         Most := Natural'Max (Most, Loops);
      end loop;
      for Circles in 1 .. Most loop
         for Acount in 0 .. N loop
            if Counts (Circles) (Acount) /= 0 then
               L.Scale
                 (Power, Integer_64 (Counts (Circles) (Acount)), Tmp, Ok);
               L.Shifted (Tmp, 2 * Acount - N, Term, Ok);
               L.Add (Total, Term, Tmp, Ok);
               Total := Tmp;
            end if;
         end loop;
         if Circles < Most then
            L.Mul (Power, Loop_Value, Tmp, Ok);
            Power := Tmp;
         end if;
         if not Ok then
            return
              Poly_Results.Unavailable
                ("the bracket state or polynomial exceeds its storage");
         end if;
      end loop;
      return (True, No_Value, 0, 0, Total);
   end Kauffman_Bracket;
   function Jones_Polynomial (Pd : Pd_Code) return Poly_Results.Result is
      B                         : constant Poly_Results.Result :=
        Kauffman_Bracket (Pd);
      W                         : constant Integer := Writhe (Pd);
      Coeffs                    : L.Coeff_Array (0 .. Laurent_Terms - 1) :=
        [others => 0];
      Low, High, Start, K, At_K : Integer;
      Fail                      : constant String :=
        "the bracket state or polynomial exceeds its storage";
   begin
      if not B.Has_Value then
         return B;
      end if;
      if B.Value.Length = 0 then
         return Poly_Results.Unavailable (Fail);
      end if;
      Low := Integer (B.Value.Low);
      High := Low + B.Value.Length - 1;
      Start := (3 * W - High) / 2;
      for I in 0 .. B.Value.Length - 1 loop
         if B.Value.Coeffs (I) /= 0 then
            K := Low + I - 3 * W;
            if K rem 2 /= 0 then
               return Poly_Results.Unavailable (Fail);
            end if;
            At_K := (-K) / 2 - Start;
            if At_K not in Coeffs'Range
              or else B.Value.Coeffs (I) = Integer_64'First
            then
               return Poly_Results.Unavailable (Fail);
            end if;
            Coeffs (At_K) :=
              (if W mod 2 = 0
               then B.Value.Coeffs (I)
               else -B.Value.Coeffs (I));
         end if;
      end loop;
      return (True, No_Value, 0, 0, L.Make (Start, Coeffs));
   end Jones_Polynomial;
   procedure Extreme
     (Pd       : Pd_Code;
      All_A    : Boolean;
      Circles  : out Positive;
      Adequate : out Boolean);
   procedure Extreme
     (Pd       : Pd_Code;
      All_A    : Boolean;
      Circles  : out Positive;
      Adequate : out Boolean)
   is
      Parent : Parent_Array := [for I in Parent_Array'Range => I];
      Count  : Integer := 2 * Pd.Count;
      M      : Natural;
   begin
      for X in 0 .. Pd.Count - 1 loop
         declare
            C : constant Crossing := Pd.Crossings (X);
         begin
            if All_A then
               Join (Parent, C (0), C (1), M);
               Count := Count - M;
               Join (Parent, C (2), C (3), M);
               Count := Count - M;
            else
               Join (Parent, C (0), C (3), M);
               Count := Count - M;
               Join (Parent, C (1), C (2), M);
               Count := Count - M;
            end if;
         end;
      end loop;
      Adequate := True;
      for X in 0 .. Pd.Count - 1 loop
         declare
            C     : constant Crossing := Pd.Crossings (X);
            Other : constant Edge_Label := (if All_A then C (2) else C (1));
         begin
            if Root (Parent, Natural (C (0))) = Root (Parent, Natural (Other))
            then
               Adequate := False;
            end if;
         end;
      end loop;
      Circles := Positive'Max (1, Count);
   end Extreme;
   function All_A_State_Circles (Pd : Pd_Code) return Positive is
      C : Positive;
      A : Boolean;
   begin
      Extreme (Pd, True, C, A);
      return C;
   end All_A_State_Circles;
   function All_B_State_Circles (Pd : Pd_Code) return Positive is
      C : Positive;
      A : Boolean;
   begin
      Extreme (Pd, False, C, A);
      return C;
   end All_B_State_Circles;
   function Is_Plus_Adequate (Pd : Pd_Code) return Boolean is
      C : Positive;
      A : Boolean;
   begin
      Extreme (Pd, True, C, A);
      return A;
   end Is_Plus_Adequate;
   function Is_Minus_Adequate (Pd : Pd_Code) return Boolean is
      C : Positive;
      A : Boolean;
   begin
      Extreme (Pd, False, C, A);
      return A;
   end Is_Minus_Adequate;
end Ricemath_Knots.Bracket;
