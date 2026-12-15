with Interfaces;

package body Ricemath_Knots.Moves
  with SPARK_Mode => On
is
   use type Interfaces.Unsigned_8;
   function Mirror (Pd : Pd_Code) return Pd_Code is
      Image : Pd_Code := Pd;
   begin
      for X in 0 .. Pd.Count - 1 loop
         Image := B.Switched (Image, X).Value;
      end loop;
      return Image;
   end Mirror;
   function Seifert_Circle_Count (Pd : Pd_Code) return Positive is
      Parent : array (Edge_Label range 0 .. 128) of Edge_Label :=
        [for I in Edge_Label range 0 .. 128 => I];
      Count  : Natural := 0;
      function Root (E : Edge_Label) return Edge_Label;
      function Root (E : Edge_Label) return Edge_Label is
         R : Edge_Label := E;
      begin
         while Parent (R) /= R loop
            R := Parent (R);
         end loop;
         return R;
      end Root;
   begin
      if Pd.Count = 0 then
         return 1;
      end if;
      for X in 0 .. Pd.Count - 1 loop
         declare
            R : constant Roles := B.Get_Roles (Pd, X);
         begin
            Parent (Root (R.Under_In)) := Root (R.Over_Out);
            Parent (Root (R.Over_In)) := Root (R.Under_Out);
         end;
      end loop;
      for E in Edge_Label range 1 .. Edge_Label (2 * Pd.Count) loop
         Count := Count + Boolean'Pos (Root (E) = E);
      end loop;
      return Count;
   end Seifert_Circle_Count;
   function Is_Alternating (Pd : Pd_Code) return Boolean is
      Under, Over : array (Edge_Label range 0 .. 128) of Natural :=
        [others => 0];
   begin
      for C of Pd.Crossings (0 .. Pd.Count - 1) loop
         Under (C (0)) := Under (C (0)) + 1;
         Under (C (2)) := Under (C (2)) + 1;
         Over (C (1)) := Over (C (1)) + 1;
         Over (C (3)) := Over (C (3)) + 1;
      end loop;
      return
        (for all E in Edge_Label range 1 .. Edge_Label (2 * Pd.Count) =>
           Under (E) = 1 and Over (E) = 1);
   end Is_Alternating;
   function Is_Kink (Pd : Pd_Code; X : Natural) return Boolean;
   function Is_Kink (Pd : Pd_Code; X : Natural) return Boolean is
      R : constant Roles := B.Get_Roles (Pd, X);
   begin
      return R.Under_Out = R.Over_In or R.Over_Out = R.Under_In;
   end Is_Kink;
   function Kink_Count (Pd : Pd_Code) return Natural is
      Count : Natural := 0;
   begin
      for X in 0 .. Pd.Count - 1 loop
         Count := Count + Boolean'Pos (Is_Kink (Pd, X));
      end loop;
      return Count;
   end Kink_Count;
   function Remove_Kinks (Pd : Pd_Code) return B.Smooth_Results.Result is
      Current    : Pd_Code := Pd;
      Circles, X : Natural := 0;
   begin
      loop
         X := 0;
         while X < Current.Count and then not Is_Kink (Current, X) loop
            X := X + 1;
         end loop;
         exit when X = Current.Count;
         declare
            R : constant B.Smooth_Results.Result := B.Smoothed (Current, X);
         begin
            if not R.Has_Value then
               return R;
            end if;
            Circles := Circles + Natural'Max (1, R.Value.Circles) - 1;
            Current := R.Value.Diagram;
         end;
      end loop;
      return (True, No_Value, 0, 0, (Current, Circles));
   end Remove_Kinks;
end Ricemath_Knots.Moves;
