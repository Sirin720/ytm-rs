extern double atan2(double y, double x);
extern double log10(double x);
extern int *__errno_location(void);

float __wrap_atan2f(float y, float x) {
    return (float)atan2((double)y, (double)x);
}

float __wrap_log10f(float x) {
    return (float)log10((double)x);
}

int __wrap_pidfd_spawnp(void *pidfd, const char *file, const void *file_actions,
                        const void *attrp, char *const argv[], char *const envp[]) {
    (void)pidfd; (void)file; (void)file_actions; (void)attrp; (void)argv; (void)envp;
    *__errno_location() = 38; /* ENOSYS */
    return -1;
}

int __wrap_pidfd_getpid(int fd) {
    (void)fd;
    *__errno_location() = 38; /* ENOSYS */
    return -1;
}
