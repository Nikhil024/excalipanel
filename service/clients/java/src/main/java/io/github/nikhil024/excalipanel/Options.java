package io.github.nikhil024.excalipanel;

/**
 * What can be said with a request, besides what it's about.
 *
 * @param expectedRevision what the answer said when you read it. If somebody changed the same since, nothing is done
 * @param idempotencyKey made up by itself if there's none, so that asking again does it once. Give one of your own to have that also after a restart
 */
public record Options(Long expectedRevision, String idempotencyKey) {
    public static final Options NONE = new Options(null, null);

    public static Options expecting(Long revision) {
        return new Options(revision, null);
    }

    public static Options once(String idempotencyKey) {
        return new Options(null, idempotencyKey);
    }
}
