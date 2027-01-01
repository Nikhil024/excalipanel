// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A session that begins. */
public final class NewWork extends Thing {
    /** What it calls itself. Without it, it's what the key is called. */
    public String agent() {
        return read("agent", String.class);
    }

    public NewWork agent(String value) {
        put("agent", value);
        return this;
    }

    /** Whether nobody else may work there meanwhile. It's refused if somebody does, and it needs objects or files. */
    public Boolean alone() {
        return read("alone", Boolean.class);
    }

    public NewWork alone(Boolean value) {
        put("alone", value);
        return this;
    }

    /** Files or folders that it's going to change, from the top of the repository on. */
    public List<String> files() {
        return readList("files", String.class);
    }

    public NewWork files(List<String> value) {
        put("files", value);
        return this;
    }

    /** Up to 64 letters, digits, - and _. With one of your own, asking again begins no other one. */
    public String id() {
        return read("id", String.class);
    }

    public NewWork id(String value) {
        put("id", value);
        return this;
    }

    /** What it's about: ids or names. Say what something is in if several have its name, as in `Shop / Web`. Without these and files it's found by what the task says. */
    public List<String> objects() {
        return readList("objects", String.class);
    }

    public NewWork objects(List<String> value) {
        put("objects", value);
        return this;
    }

    /** The id of a proposal that it works on. */
    public String proposal() {
        return read("proposal", String.class);
    }

    public NewWork proposal(String value) {
        put("proposal", value);
        return this;
    }

    /** The name, the address or the id of the repository. Only needed if the landscape has several. */
    public String repository() {
        return read("repository", String.class);
    }

    public NewWork repository(String value) {
        put("repository", value);
        return this;
    }

    /** What it's about to do, in a sentence or two. */
    public String task() {
        return read("task", String.class);
    }

    public NewWork task(String value) {
        put("task", value);
        return this;
    }
}
