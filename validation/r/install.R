# Installs the packages used by reference.R into the user library, at the versions listed in
# packages.txt (from the CRAN archive when CRAN has a newer version).
#
#   Rscript --vanilla validation/r/install.R

lib <- Sys.getenv("R_LIBS_USER")
if (!nzchar(lib)) lib <- .libPaths()[1]
dir.create(lib, recursive = TRUE, showWarnings = FALSE)
.libPaths(c(lib, .libPaths()))
options(repos = c(CRAN = "https://cloud.r-project.org"))

here <- dirname(normalizePath(sub("^--file=", "", grep("^--file=", commandArgs(FALSE), value = TRUE)[1])))
spec <- read.table(file.path(here, "packages.txt"), sep = "\t", comment.char = "#",
                   col.names = c("package", "version"), stringsAsFactors = FALSE)
base <- rownames(installed.packages(priority = "recommended"))
for (i in seq_len(nrow(spec))) {
  p <- spec$package[i]; v <- spec$version[i]
  have <- tryCatch(as.character(utils::packageVersion(p)), error = function(e) "")
  if (identical(have, gsub("-", ".", v)) || identical(have, v)) next
  if (p %in% base) {
    message(sprintf("%s %s comes with R (installed: %s)", p, v, have))
    next
  }
  current <- tryCatch(available.packages()[p, "Version"], error = function(e) NA)
  if (!is.na(current) && current == v) {
    install.packages(p, lib = lib)
  } else {
    url <- sprintf("https://cloud.r-project.org/src/contrib/Archive/%s/%s_%s.tar.gz", p, p, v)
    install.packages(url, repos = NULL, type = "source", lib = lib)
  }
}
bad <- character(0)
for (i in seq_len(nrow(spec))) {
  p <- spec$package[i]; v <- spec$version[i]
  have <- tryCatch(as.character(utils::packageVersion(p)), error = function(e) "absent")
  cat(sprintf("%-10s %s\n", p, have))
  if (have == "absent" || (!(p %in% base) && !identical(have, gsub("-", ".", v)) && !identical(have, v))) {
    bad <- c(bad, sprintf("%s (expected %s, got %s)", p, v, have))
  }
}
if (length(bad)) stop("Missing or mismatched R packages: ", paste(bad, collapse = ", "))
