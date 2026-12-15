package body Ricemath_Knots.Braids
  with SPARK_Mode => On
is
   use Interfaces;
   subtype Pd_Result is Pd_Results.Result;
   subtype Word_Result is Word_Results.Result;
   function Bad (Reason : String) return Pd_Result
   is (Pd_Results.Invalid ("crossings", Reason));
   function New_Braid
     (Strands : Integer; Letters : Integer_Array) return Word_Result
   is (if Strands not in 2 .. Max_Strands
       then Word_Results.Invalid ("strands", "must be in 2..=MAX_STRANDS")
       elsif Letters'Length > Max_Letters
       then Word_Results.Invalid ("letters", "more than MAX_LETTERS letters")
       elsif (for some L of Letters => L = 0 or L <= -Strands or L >= Strands)
       then
         Word_Results.Invalid
           ("letters", "each letter is +-1 ..= +-(strands - 1)")
       else
         (True,
          No_Value,
          0,
          0,
          (Strands,
           Letters'Length,
           [for I in 0 .. Max_Letters - 1 =>
              (if I < Letters'Length
               then Integer_8 (Letters (Letters'First + I))
               else 0)])));
   function Crossing_Count (Pd : Pd_Code) return Natural
   is (Pd.Count);
   function Tuple (Pd : Pd_Code; X : Natural) return Integer_Array
   is ([for E of Pd.Crossings (X) => Integer (E)]);
   function Get_Roles (Pd : Pd_Code; X : Natural) return Roles is
      C   : constant Crossing := Pd.Crossings (X);
      Pos : constant Boolean :=
        (Pd.Positive and Shift_Left (Unsigned_64'(1), X)) /= 0;
   begin
      return
        (if Pos
         then (C (0), C (2), C (3), C (1), True)
         else (C (0), C (2), C (1), C (3), False));
   end Get_Roles;
   function Component_Count (Pd : Pd_Code) return Positive is
      N : Natural := 0;
   begin
      for S of Pd.Starts loop
         N := N + Boolean'Pos (S);
      end loop;
      return Positive'Max (1, N);
   end Component_Count;
   type Darts is array (Natural range 0 .. 128, 0 .. 1) of Integer;
   type Edge_Map is array (Natural range 0 .. 255) of Natural;
   type Seen_Darts is array (Natural range 0 .. 255) of Boolean;
   function Label (Pd : Pd_Code; D : Natural) return Natural
   is (Natural (Pd.Crossings (D / 4) (D mod 4)));
   function Other (Pd : Pd_Code; Occ : Darts; D : Natural) return Natural
   is (Natural
         (if Occ (Label (Pd, D), 0) = D
          then Occ (Label (Pd, D), 1)
          else Occ (Label (Pd, D), 0)));
   function Direction
     (Pd : Pd_Code; Occ : Darts; M, H0 : Natural) return Integer;
   function Direction
     (Pd : Pd_Code; Occ : Darts; M, H0 : Natural) return Integer
   is
      E                  : Natural := M;
      H                  : Natural := H0;
      K                  : Natural := 1;
      Tail, Next, E2, H2 : Natural;
   begin
      loop
         Tail := Other (Pd, Occ, H);
         exit when H mod 4 = 2 or Tail mod 4 = 0;
         Next := (H / 4) * 4 + (H mod 4 + 2) mod 4;
         E2 := Label (Pd, Next);
         H2 := Other (Pd, Occ, Next);
         if E2 = M then
            return (if K = 1 then -1 elsif H2 = H0 then Integer (K) else 0);
         end if;
         exit when E2 /= E + 1 or K > 2 * Pd.Count;
         E := E2;
         H := H2;
         K := K + 1;
      end loop;
      return 0;
   end Direction;
   function Planar (Pd : Pd_Code; Occ : Darts) return Boolean;
   function Planar (Pd : Pd_Code; Occ : Darts) return Boolean is
      Seen             : Seen_Darts := [others => False];
      Parent           : Edge_Map := [for I in 0 .. 255 => I];
      Faces, Pieces, D : Natural := 0;
      function Root (X : Natural) return Natural;
      function Root (X : Natural) return Natural is
         R : Natural := X;
      begin
         while Parent (R) /= R loop
            R := Parent (R);
         end loop;
         return R;
      end Root;
   begin
      for I in 1 .. 2 * Pd.Count loop
         Parent (Root (Occ (I, 0) / 4)) := Root (Occ (I, 1) / 4);
      end loop;
      for I in 0 .. Pd.Count - 1 loop
         Pieces := Pieces + Boolean'Pos (Root (I) = I);
      end loop;
      for I in 0 .. 4 * Pd.Count - 1 loop
         if not Seen (I) then
            Faces := Faces + 1;
            D := I;
            while not Seen (D) loop
               Seen (D) := True;
               D := Other (Pd, Occ, D);
               D := (D / 4) * 4 + (D mod 4 + 1) mod 4;
            end loop;
         end if;
      end loop;
      return Pd.Count = 0 or Faces = Pd.Count + 2 * Pieces;
   end Planar;
   function Oriented (Input : Pd_Code; Occ : Darts) return Pd_Result;
   function Oriented (Input : Pd_Code; Occ : Darts) return Pd_Result is
      Pd      : Pd_Code := Input;
      Head    : array (Natural range 0 .. 128) of Integer := [others => -1];
      D, E, H : Natural;
      A, B    : Integer;
   begin
      for M in 1 .. 2 * Pd.Count loop
         if Head (M) = -1 then
            A := Direction (Pd, Occ, M, Occ (M, 0));
            B := Direction (Pd, Occ, M, Occ (M, 1));
            if A = -1 or B = -1 then
               return Bad ("a component has one edge");
            end if;
            if (A > 0) = (B > 0) then
               return
                 Bad
                   ("the orientation of a component is not defined"
                    & " by the labels"
                    & " and the under passes");
            end if;
            Pd.Starts (M - 1) := True;
            E := M;
            H := Natural (if A > 0 then Occ (M, 0) else Occ (M, 1));
            while Head (E) = -1 loop
               Head (E) := H;
               D := (H / 4) * 4 + (H mod 4 + 2) mod 4;
               E := Label (Pd, D);
               H := Other (Pd, Occ, D);
            end loop;
         end if;
      end loop;
      for X in 0 .. Pd.Count - 1 loop
         if Head (Integer (Pd.Crossings (X) (3))) = 4 * X + 3 then
            Pd.Positive := Pd.Positive or Shift_Left (Unsigned_64'(1), X);
         end if;
      end loop;
      return (True, No_Value, 0, 0, Pd);
   end Oriented;
   function New_Pd (Labels : Integer_Array) return Pd_Result is
      Pd  : Pd_Code;
      Occ : Darts := [others => [others => -1]];
      A   : Integer;
   begin
      if Labels'Length / 4 > Max_Crossings then
         return Bad ("more than MAX_CROSSINGS crossings");
      end if;
      if Labels'Length mod 4 /= 0 then
         return Bad ("labels");
      end if;
      Pd.Count := Labels'Length / 4;
      for I in 0 .. Labels'Length - 1 loop
         A := Labels (Labels'First + I);
         if A not in 1 .. 2 * Pd.Count then
            return Bad ("a label is outside 1..=2n");
         end if;
         Pd.Crossings (I / 4) (I mod 4) := Edge_Label (A);
         if Occ (A, 1) /= -1 then
            return Bad ("a label appears more than twice");
         end if;
         Occ (A, Boolean'Pos (Occ (A, 0) /= -1)) := I;
      end loop;
      for I in 1 .. 2 * Pd.Count loop
         if Occ (I, 1) = -1 then
            return Bad ("a label appears once");
         end if;
      end loop;
      if not Planar (Pd, Occ) then
         return Bad ("the diagram is not planar");
      end if;
      return Oriented (Pd, Occ);
   end New_Pd;
   type Label_Map is array (Edge_Label) of Edge_Label;
   type Roles_Array is array (Natural range 0 .. Max_Crossings - 1) of Roles;
   function Relabel (R : Roles_Array; Count : Natural) return Pd_Result;
   function Relabel (R : Roles_Array; Count : Natural) return Pd_Result is
      Next, Map : Label_Map := [others => 0];
      Label     : Edge_Label := 1;
      E         : Edge_Label;
      Pd        : Pd_Code;
   begin
      for S of R (0 .. Count - 1) loop
         Next (S.Under_In) := S.Under_Out;
         Next (S.Over_In) := S.Over_Out;
      end loop;
      for M in Next'Range loop
         if Next (M) /= 0 and Map (M) = 0 then
            Pd.Starts (Natural (Label) - 1) := True;
            E := M;
            while Map (E) = 0 loop
               Map (E) := Label;
               Label := Label + 1;
               E := Next (E);
            end loop;
         end if;
      end loop;
      Pd.Count := Count;
      for X in 0 .. Count - 1 loop
         declare
            S : constant Roles := R (X);
         begin
            Pd.Crossings (X) :=
              [Map (S.Under_In),
               Map (if S.Positive then S.Over_Out else S.Over_In),
               Map (S.Under_Out),
               Map (if S.Positive then S.Over_In else S.Over_Out)];
            if S.Positive then
               Pd.Positive := Pd.Positive or Shift_Left (Unsigned_64'(1), X);
            end if;
         end;
      end loop;
      return (True, No_Value, 0, 0, Pd);
   end Relabel;
   function Braid_Closure (B : Braid_Word) return Pd_Result is
      Touched : array (Natural range 1 .. Max_Strands) of Boolean :=
        [others => False];
      Cur     : array (Natural range 1 .. Max_Strands) of Edge_Label :=
        [for I in 1 .. Max_Strands => Edge_Label (I)];
      R       : Roles_Array;
      Fresh   : Edge_Label := Edge_Label (B.Strands + 1);
      Ai, Bi  : Edge_Label;
      I       : Natural;
   begin
      for X in 0 .. B.Length - 1 loop
         I := abs Integer (B.Letters (X));
         Touched (I) := True;
         Touched (I + 1) := True;
      end loop;
      if (for some P in 1 .. B.Strands => not Touched (P)) then
         return
           Pd_Results.Invalid
             ("b", "every strand position must take part in a letter");
      end if;
      for X in 0 .. B.Length - 1 loop
         I := abs Integer (B.Letters (X));
         Ai := Cur (I);
         Bi := Cur (I + 1);
         R (X) := (Bi, Fresh + 1, Ai, Fresh, True);
         if B.Letters (X) < 0 then
            R (X) := (Ai, Fresh, Bi, Fresh + 1, False);
         end if;
         Cur (I + 1) := Fresh;
         Cur (I) := Fresh + 1;
         Fresh := Fresh + 2;
      end loop;
      for P in 1 .. B.Strands loop
         for S of R (0 .. B.Length - 1) loop
            if S.Under_Out = Cur (P) then
               S.Under_Out := Edge_Label (P);
            end if;
            if S.Over_Out = Cur (P) then
               S.Over_Out := Edge_Label (P);
            end if;
         end loop;
      end loop;
      return Relabel (R, B.Length);
   end Braid_Closure;
   function Exponent_Sum (B : Braid_Word) return Integer is
      Sum : Integer := 0;
   begin
      for X in 0 .. B.Length - 1 loop
         Sum := Sum + (if B.Letters (X) > 0 then 1 else -1);
      end loop;
      return Sum;
   end Exponent_Sum;
   function Switched (Pd : Pd_Code; X : Natural) return Pd_Result is
      Out_Pd : Pd_Code := Pd;
      R      : Roles;
   begin
      if X >= Pd.Count then
         return
           Pd_Results.Invalid ("crossing", "must be below the crossing count");
      end if;
      R := Get_Roles (Pd, X);
      Out_Pd.Crossings (X) :=
        (if R.Positive
         then [R.Over_In, R.Under_In, R.Over_Out, R.Under_Out]
         else [R.Over_In, R.Under_Out, R.Over_Out, R.Under_In]);
      Out_Pd.Positive := Out_Pd.Positive xor Shift_Left (Unsigned_64'(1), X);
      return (True, No_Value, 0, 0, Out_Pd);
   end Switched;
   function Smoothed (Pd : Pd_Code; X : Natural) return Smooth_Results.Result
   is
      Rest     : Roles_Array;
      M, Loops : Natural := 0;
      R        : Roles;
      Oi, Uo   : Edge_Label;
      procedure Substitute (Old, Fresh : Edge_Label);
      procedure Substitute (Old, Fresh : Edge_Label) is
      begin
         for S of Rest (0 .. M - 1) loop
            if S.Under_In = Old then
               S.Under_In := Fresh;
            end if;
            if S.Under_Out = Old then
               S.Under_Out := Fresh;
            end if;
            if S.Over_In = Old then
               S.Over_In := Fresh;
            end if;
            if S.Over_Out = Old then
               S.Over_Out := Fresh;
            end if;
         end loop;
      end Substitute;
   begin
      if X >= Pd.Count then
         return
           Smooth_Results.Invalid
             ("crossing", "must be below the crossing count");
      end if;
      R := Get_Roles (Pd, X);
      for I in 0 .. Pd.Count - 1 loop
         if I /= X then
            Rest (M) := Get_Roles (Pd, I);
            M := M + 1;
         end if;
      end loop;
      Oi := R.Over_In;
      Uo := R.Under_Out;
      if R.Under_In = R.Over_Out then
         Loops := Loops + 1;
      else
         Substitute (R.Over_Out, R.Under_In);
         if Oi = R.Over_Out then
            Oi := R.Under_In;
         end if;
         if Uo = R.Over_Out then
            Uo := R.Under_In;
         end if;
      end if;
      if Oi = Uo then
         Loops := Loops + 1;
      else
         Substitute (Uo, Oi);
      end if;
      if M = 0 then
         return
           (True,
            No_Value,
            0,
            0,
            (Pd_Code'(others => <>), Natural'Max (1, Loops) - 1));
      end if;
      return (True, No_Value, 0, 0, (Relabel (Rest, M).Value, Loops));
   end Smoothed;
end Ricemath_Knots.Braids;
