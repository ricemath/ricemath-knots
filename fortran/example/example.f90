program example
  use, intrinsic :: iso_c_binding, only: c_int64_t
  use ricemath_knots
  implicit none
  type(rm_braid) :: b
  type(rm_pd) :: pd
  type(rm_laurent) :: jones
  type(rm_detail) :: detail
  integer(c_int64_t) :: det
  integer :: status, n

  ! The closure of the braid s1 s1 s1 is the trefoil knot.
  b%strands = 2
  b%len = 3
  b%letters(1:3) = [1, 1, 1]
  call rm_braid_closure(b, pd, status)
  if (status /= 0) error stop "closure failed"

  call rm_knot_determinant(pd, det, status)
  print '(A,I0)', "determinant: ", det
  call rm_component_count(pd, n, status)
  print '(A,I0)', "components: ", n
  call rm_jones_polynomial(pd, jones, status)
  print '(A,I0,A,*(I0,1X))', "jones: low=", jones%low, " coeffs=", jones%coeffs(1:jones%len)

  ! A diagram with a wrong label gives an error, not a stop.
  pd%count = 1
  pd%crossings(:, 1) = [1, 1, 1, 1]
  call rm_knot_determinant(pd, det, status, detail)
  print '(A,A)', "error: ", rm_error_kind_name(rm_error_kind(status))
  print '(A,A)', "field: ", rm_detail_text(detail%field)
end program example
