// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Why a job failed. */
public final class JobProblem extends Thing {
    /** The same words as in the answers of other operations, such as `wrong` or `not-allowed`. */
    public String error() {
        return read("error", String.class);
    }

    public JobProblem error(String value) {
        put("error", value);
        return this;
    }

    /** What's wrong with the file. */
    public List<FileIssue> issues() {
        return readList("issues", FileIssue.class);
    }

    public JobProblem issues(List<FileIssue> value) {
        put("issues", value);
        return this;
    }

    public String message() {
        return read("message", String.class);
    }

    public JobProblem message(String value) {
        put("message", value);
        return this;
    }

    /** How many more there are. */
    public Long more() {
        return read("more", Long.class);
    }

    public JobProblem more(Long value) {
        put("more", value);
        return this;
    }
}
