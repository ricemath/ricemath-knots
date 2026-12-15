with Ricemath_Knots.Braids;

generic
package Ricemath_Knots.Moves with SPARK_Mode => On is
   package B is new Ricemath_Knots.Braids;
   --  Switch all crossings, keeping labels and orientation; unitless, no errors.
   function Mirror (Pd : Pd_Code) return Pd_Code;
   --  Count classes after joining under-in to over-out and over-in to under-out.
   --  Unitless; the unknot gives one circle. No errors.
   function Seifert_Circle_Count (Pd : Pd_Code) return Positive;
   --  One under and one over end per edge; unitless, empty is true, no errors.
   function Is_Alternating (Pd : Pd_Code) return Boolean;
   --  Count under-out=over-in or over-out=under-in; unitless, no errors.
   function Kink_Count (Pd : Pd_Code) return Natural;
   --  Smooth first kinks and discard their loops, adding max(extra-1,0).
   --  Unitless; smoothing errors propagate. The unknot gives zero extra circles.
   function Remove_Kinks (Pd : Pd_Code) return B.Smooth_Results.Result;
end Ricemath_Knots.Moves;
