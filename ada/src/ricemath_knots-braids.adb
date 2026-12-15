package body Ricemath_Knots.Braids
  with SPARK_Mode => On
is
   use type Interfaces.Unsigned_64;
   use type Interfaces.Integer_8;
   function Bad (Reason : String) return Pd_Results.Result
   is (False,
       Invalid_Input,
       9,
       Reason'Length,
       (Invalid_Input, 9, Reason'Length, Reason, "crossings"));

   function New_Braid
     (Strands : Integer; Letters : Integer_Array) return Word_Results.Result
   is
      W : Braid_Word;
      function Fail (Name, Reason : String) return Word_Results.Result
      is (False,
          Invalid_Input,
          Name'Length,
          Reason'Length,
          (Invalid_Input, Name'Length, Reason'Length, Reason, Name));
   begin
      if Strands not in 2 .. Max_Strands then
         return Fail ("strands", "must be in 2..=MAX_STRANDS");
      end if;
      if Letters'Length > Max_Letters then
         return Fail ("letters", "more than MAX_LETTERS letters");
      end if;
      for L of Letters loop
         if L = 0 or L <= -Strands or L >= Strands then
            return Fail ("letters", "each letter is +-1 ..= +-(strands - 1)");
         end if;
      end loop;
      W.Strands := Strands;
      W.Length := Letters'Length;
      for I in Letters'Range loop
         W.Letters (I - Letters'First) := Interfaces.Integer_8 (Letters (I));
      end loop;
      return (True, No_Value, 0, 0, W);
   end New_Braid;

   function Crossing_Count (Pd : Pd_Code) return Natural
   is (Pd.Count);
   function Tuple (Pd : Pd_Code; X : Natural) return Integer_Array
   is ([for E of Pd.Crossings (X) => Integer (E)]);
   function Get_Roles (Pd : Pd_Code; X : Natural) return Roles is
      C   : constant Crossing := Pd.Crossings (X);
      Pos : constant Boolean :=
        (Pd.Positive and Interfaces.Shift_Left (Interfaces.Unsigned_64'(1), X))
        /= 0;
   begin
      return
        (C (0),
         C (2),
         (if Pos then C (3) else C (1)),
         (if Pos then C (1) else C (3)),
         Pos);
   end Get_Roles;
   function Component_Count (Pd : Pd_Code) return Positive is
      N : Natural := 0;
   begin
      for S of Pd.Starts loop
         if S then
            N := N + 1;
         end if;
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
         if H mod 4 = 2 or Tail mod 4 = 0 then
            return 0;
         end if;
         Next := (H / 4) * 4 + (H mod 4 + 2) mod 4;
         E2 := Label (Pd, Next);
         H2 := Other (Pd, Occ, Next);
         if E2 = M then
            if K = 1 then
               return -1;
            end if;
            return (if H2 = H0 then Integer (K) else 0);
         end if;
         if E2 /= E + 1 or K > 2 * Pd.Count then
            return 0;
         end if;
         E := E2;
         H := H2;
         K := K + 1;
      end loop;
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
         if Root (I) = I then
            Pieces := Pieces + 1;
         end if;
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
   function Oriented (Input : Pd_Code; Occ : Darts) return Pd_Results.Result;
   function Oriented (Input : Pd_Code; Occ : Darts) return Pd_Results.Result is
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
            Pd.Positive :=
              Pd.Positive
              or Interfaces.Shift_Left (Interfaces.Unsigned_64'(1), X);
         end if;
      end loop;
      return (True, No_Value, 0, 0, Pd);
   end Oriented;
   function New_Pd (Labels : Integer_Array) return Pd_Results.Result is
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
         if Occ (A, 0) = -1 then
            Occ (A, 0) := I;
         elsif Occ (A, 1) = -1 then
            Occ (A, 1) := I;
         else
            return Bad ("a label appears more than twice");
         end if;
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
   type Roles_Array is array (Natural range 0 .. Max_Crossings - 1) of Roles;
   function Relabel
     (R : Roles_Array; Count : Natural) return Pd_Results.Result;
   function Relabel (R : Roles_Array; Count : Natural) return Pd_Results.Result
   is
      Next, Map : Edge_Map := [others => 0];
      Label     : Natural := 1;
      E         : Natural;
      Pd        : Pd_Code;
   begin
      for S of R (0 .. Count - 1) loop
         Next (Natural (S.Under_In)) := Natural (S.Under_Out);
         Next (Natural (S.Over_In)) := Natural (S.Over_Out);
      end loop;
      Label := 1;
      for M in Next'Range loop
         if Next (M) /= 0 and Map (M) = 0 then
            Pd.Starts (Label - 1) := True;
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
              [Edge_Label (Map (Natural (S.Under_In))),
               Edge_Label
                 (Map
                    (Natural (if S.Positive then S.Over_Out else S.Over_In))),
               Edge_Label (Map (Natural (S.Under_Out))),
               Edge_Label
                 (Map
                    (Natural (if S.Positive then S.Over_In else S.Over_Out)))];
            if S.Positive then
               Pd.Positive :=
                 Pd.Positive
                 or Interfaces.Shift_Left (Interfaces.Unsigned_64'(1), X);
            end if;
         end;
      end loop;
      return (True, No_Value, 0, 0, Pd);
   end Relabel;
   function Braid_Closure (B : Braid_Word) return Pd_Results.Result is
      Touched   : array (Natural range 1 .. Max_Strands) of Boolean :=
        [others => False];
      Cur       : Edge_Map := [for I in 0 .. 255 => I];
      R         : Roles_Array;
      Fresh     : Natural := B.Strands + 1;
      I, Ai, Bi : Natural;
   begin
      for X in 0 .. B.Length - 1 loop
         I := abs Integer (B.Letters (X));
         Touched (I) := True;
         Touched (I + 1) := True;
      end loop;
      for P in 1 .. B.Strands loop
         if not Touched (P) then
            return
              (False,
               Invalid_Input,
               1,
               48,
               (Invalid_Input,
                1,
                48,
                "every strand position must take part in a letter",
                "b"));
         end if;
      end loop;
      for X in 0 .. B.Length - 1 loop
         I := abs Integer (B.Letters (X));
         Ai := Cur (I);
         Bi := Cur (I + 1);
         R (X) :=
           (if B.Letters (X) > 0
            then
              (Edge_Label (Bi),
               Edge_Label (Fresh + 1),
               Edge_Label (Ai),
               Edge_Label (Fresh),
               True)
            else
              (Edge_Label (Ai),
               Edge_Label (Fresh),
               Edge_Label (Bi),
               Edge_Label (Fresh + 1),
               False));
         Cur (I + 1) := Fresh;
         Cur (I) := Fresh + 1;
         Fresh := Fresh + 2;
      end loop;
      for P in 1 .. B.Strands loop
         for S of R (0 .. B.Length - 1) loop
            if Natural (S.Under_Out) = Cur (P) then
               S.Under_Out := Edge_Label (P);
            end if;
            if Natural (S.Over_Out) = Cur (P) then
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
end Ricemath_Knots.Braids;
