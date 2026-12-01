require "matrix"

points = File.readlines(File.join(__dir__, "question", "145622513871043.txt")).map do |line|
  line.split.map(&:to_f)
end

design = Matrix.rows(points.map { |x, _| (0..5).map { |k| (x / 10.0)**k } })
observations = Vector.elements(points.map(&:last))
transpose = design.transpose
scaled = (transpose * design).lup.solve(transpose * observations)
coefficients = scaled.to_a.each_with_index.map { |v, k| v / 10**k }.reverse
puts coefficients.map { |v| format("%.10f", v) }.join(":")
