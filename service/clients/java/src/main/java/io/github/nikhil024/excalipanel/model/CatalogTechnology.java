// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A technology that everybody can use. Its id can be given to an object or a connection of any landscape. */
public final class CatalogTechnology extends Thing {
    /** Such as `Database`. Only of those that come with the app, and so are the next two. */
    public String category() {
        return read("category", String.class);
    }

    public CatalogTechnology category(String value) {
        put("category", value);
        return this;
    }

    public String color() {
        return read("color", String.class);
    }

    public CatalogTechnology color(String value) {
        put("color", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public CatalogTechnology description(String value) {
        put("description", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public CatalogTechnology id(String value) {
        put("id", value);
        return this;
    }

    /** What's on its badge. */
    public String letters() {
        return read("letters", String.class);
    }

    public CatalogTechnology letters(String value) {
        put("letters", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public CatalogTechnology name(String value) {
        put("name", value);
        return this;
    }

    /** Whether it has a picture, under `…/picture`. */
    public Boolean picture() {
        return read("picture", Boolean.class);
    }

    public CatalogTechnology picture(Boolean value) {
        put("picture", value);
        return this;
    }

    public TechnologySource source() {
        return read("source", TechnologySource.class);
    }

    public CatalogTechnology source(TechnologySource value) {
        put("source", value);
        return this;
    }

    public String url() {
        return read("url", String.class);
    }

    public CatalogTechnology url(String value) {
        put("url", value);
        return this;
    }
}
