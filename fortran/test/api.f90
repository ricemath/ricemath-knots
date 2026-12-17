!> Checks of the Fortran binding: values of known knots, and errors that must not stop the program.
program api
  use, intrinsic :: iso_c_binding, only: c_int64_t
  use ricemath_knots
  implicit none
  integer :: failures

  failures = 0
  call test_trefoil()
  call test_errors()
  call test_braids()
  call test_names()
  if (failures > 0) then
    write (*, '(A,I0,A)') "api: ", failures, " checks failed"
    error stop 1
  end if
  write (*, '(A)') "api: all checks passed"

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      failures = failures + 1
      write (*, '(2A)') "FAIL: ", what
    end if
  end subroutine check

  subroutine trefoil(pd)
    type(rm_pd), intent(out) :: pd
    type(rm_braid) :: b
    integer :: status
    b%strands = 2
    b%len = 3
    b%letters(1:3) = [1, 1, 1]
    call rm_braid_closure(b, pd, status)
    call check(status == 0, "braid_closure of three crossings")
  end subroutine trefoil

  subroutine test_trefoil()
    type(rm_pd) :: pd, mir
    type(rm_laurent) :: lau
    integer :: status, n, w, wm
    integer(c_int64_t) :: det
    logical :: flag
    call trefoil(pd)
    call check(pd%count == 3, "trefoil has 3 crossings")
    call rm_knot_determinant(pd, det, status)
    call check(status == 0 .and. det == 3, "determinant is 3")
    call rm_component_count(pd, n, status)
    call check(status == 0 .and. n == 1, "one component")
    call rm_is_tricolorable(pd, flag, status)
    call check(status == 0 .and. flag, "trefoil is tricolorable")
    call rm_is_alternating(pd, flag, status)
    call check(status == 0 .and. flag, "trefoil is alternating")
    call rm_writhe(pd, w, status)
    call check(status == 0 .and. abs(w) == 3, "writhe is 3 or -3")
    call rm_mirror(pd, mir, status)
    call check(status == 0, "mirror works")
    call rm_writhe(mir, wm, status)
    call check(status == 0 .and. wm == -w, "mirror negates the writhe")
    call rm_alexander_polynomial(pd, lau, status)
    call check(status == 0 .and. lau%len == 3, "Alexander polynomial has 3 terms")
    call check(all(lau%coeffs(1:3) == [1_c_int64_t, -1_c_int64_t, 1_c_int64_t]), "Alexander is 1 -1 1")
    call rm_seifert_circle_count(pd, n, status)
    call check(status == 0 .and. n == 2, "two Seifert circles")
  end subroutine test_trefoil

  subroutine test_errors()
    type(rm_pd) :: pd, big
    type(rm_laurent) :: lau
    type(rm_detail) :: detail
    type(rm_braid) :: b
    integer :: status, v
    logical :: flag
    ! One crossing whose labels are not valid: the C library rejects it.
    pd%count = 1
    pd%crossings(:, 1) = [1, 1, 1, 1]
    call rm_alexander_polynomial(pd, lau, status, detail)
    call check(status /= 0 .and. rm_error_kind(status) == RM_INVALID_INPUT, "bad PD code is rejected")
    call check(len(rm_detail_text(detail%field)) > 0, "the detail names the field")
    call check(len(rm_detail_text(detail%reason)) > 0, "the detail gives a reason")
    ! More crossings than the fixed array holds.
    big%count = 65
    call rm_writhe(big, v, status)
    call check(rm_error_kind(status) == RM_INVALID_INPUT, "65 crossings are rejected")
    call rm_is_tricolorable(big, flag, status, detail)
    call check(rm_error_kind(status) == RM_INVALID_INPUT, "65 crossings are rejected, with detail")
    ! A letter that is too large for the strand count.
    b%strands = 2
    b%len = 1
    b%letters(1) = 5
    call rm_exponent_sum(b, v, status)
    call check(rm_error_kind(status) == RM_INVALID_INPUT, "bad braid letter is rejected")
    ! A loop number that does not exist.
    pd = rm_pd()
    call rm_linking_number(pd, 0, 3, v, status)
    call check(status /= 0, "bad loop number is rejected")
    call rm_linking_number(pd, -1, 0, v, status)
    call check(status /= 0, "negative loop number is rejected")
    call rm_linking_number(pd, 0, -1, v, status, detail)
    call check(status == RM_INVALID_INPUT + 256 * 3, "a negative j is rejected at its position")
    call check(rm_detail_text(detail%field) == "j", "the detail names j")
    ! A label that does not fit a byte must not wrap round to a good label.
    pd%count = 1
    pd%crossings(:, 1) = [1, 1, 2, 2]
    call rm_writhe(pd, v, status)
    call check(status == 0, "a kink is a good diagram")
    pd%crossings(:, 1) = [257, 257, 2, 2]
    call rm_writhe(pd, v, status)
    call check(rm_error_kind(status) == RM_INVALID_INPUT, "label 257 is rejected")
    pd%crossings(:, 1) = [-255, -255, 2, 2]
    call rm_writhe(pd, v, status)
    call check(rm_error_kind(status) == RM_INVALID_INPUT, "label -255 is rejected")
    call full_diagram()
    call check(.true., "the program is still running")
  end subroutine test_errors

  ! The closure of 64 equal letters uses every label from 1 to 128.
  subroutine full_diagram()
    type(rm_braid) :: b
    type(rm_pd) :: pd
    integer :: status, v
    b%strands = 2
    b%len = 64
    b%letters = 1
    call rm_braid_closure(b, pd, status)
    call check(status == 0 .and. maxval(pd%crossings) == 128, "the largest diagram has label 128")
    call rm_writhe(pd, v, status)
    call check(status == 0 .and. abs(v) == 64, "label 128 is accepted")
  end subroutine full_diagram

  subroutine test_braids()
    type(rm_braid) :: a, b, r
    type(rm_laurent) :: entries(4)
    integer :: status, v, written
    logical :: flag
    a%strands = 3
    a%len = 2
    a%letters(1:2) = [1, -1]
    call rm_is_trivial_braid(a, flag, status)
    call check(status == 0 .and. flag, "s1 s1^-1 is trivial")
    call rm_handle_reduce(a, r, status)
    call check(status == 0 .and. r%len == 0 .and. r%strands == 3, "handle reduce gives the empty word")
    b%strands = 3
    call rm_braids_equal(a, b, flag, status)
    call check(status == 0 .and. flag, "the word equals the empty braid")
    call rm_sigma_compare(a, b, v, status)
    call check(status == 0 .and. v == 0, "equal braids compare as 0")
    a%len = 3
    a%letters(1:3) = [1, 1, 2]
    call rm_exponent_sum(a, v, status)
    call check(status == 0 .and. v == 3, "exponent sum is 3")
    b%strands = 2
    b%len = 3
    b%letters(1:3) = [1, 1, 1]
    call rm_burau_matrix(b, entries, written, status)
    call check(status == 0 .and. written == 4, "the Burau matrix of 2 strands has 4 entries")
    call rm_burau_matrix(b, entries(1:2), written, status)
    call check(status /= 0, "a buffer that is too short is rejected")
  end subroutine test_braids

  subroutine test_names()
    call check(len(rm_version()) > 0, "the version is not empty")
    call check(rm_error_kind_name(RM_INVALID_INPUT) == "invalid_input", "name of kind 1")
    call check(rm_error_kind(RM_INVALID_INPUT + 256) == RM_INVALID_INPUT, "kind of a status with position")
  end subroutine test_names

end program api
